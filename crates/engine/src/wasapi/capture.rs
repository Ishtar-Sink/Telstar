use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use ::wasapi::{AudioClient, Direction};
use windows_core::GUID;

use super::{
    devices,
    error::StreamError,
    format::{as_bytes_mut, initialize},
    graph::SourceFeed,
    hidden_session::HIDDEN_SESSION,
    worker::{WorkerContext, POLL_MS},
};
use crate::{
    capture_plan::ProcessId,
    dsp::surround::{SurroundFrame, SurroundRenderer},
    frame::{milliseconds, sanitize, Frame, SILENCE},
    microphone::{MicrophoneChain, MicrophoneSettings},
    microphone_test::{MicrophoneTest, TestDeck},
};

const MAX_PACKET: usize = milliseconds(500);
const MICROPHONE_STALL_LIMIT: Duration = Duration::from_secs(2);

pub fn run_process(
    process: ProcessId,
    mut feed: SourceFeed,
    context: &WorkerContext,
) -> Result<(), StreamError> {
    let client = AudioClient::new_application_loopback_client(process, true).join()?;
    let session = Some(HIDDEN_SESSION);
    let mut surround = SurroundRenderer::default();
    let mut mixed = vec![SILENCE; MAX_PACKET];
    let mut heard = mixed.clone();
    // Sempre em 7.1, mesmo para quem toca em estéreo: com o cabo em 7.1, a conversão do Windows para
    // estéreo entrega o som cerca de 13 dB mais baixo.
    // Um programa calado pode não gerar pacotes, então a falta deles não é erro.
    read_packets(client, session, None, context, |packet: &[SurroundFrame], has_gap| {
        let (mixed, heard) = (&mut mixed[..packet.len()], &mut heard[..packet.len()]);
        surround.process(packet, feed.is_surround(), mixed, heard);
        feed.write_split(heard, mixed);
        if has_gap {
            feed.record_gap();
        }
    })
}

/// Tudo o que toca num dispositivo, já somado.
pub fn run_device(
    device_id: &str,
    mut feed: SourceFeed,
    context: &WorkerContext,
) -> Result<(), StreamError> {
    // Um cliente de captura numa saída grava o que ela toca.
    let client = devices::open(device_id)?.get_iaudioclient()?;
    read_packets(client, Some(HIDDEN_SESSION), None, context, |packet: &[Frame], has_gap| {
        feed.write(packet);
        if has_gap {
            feed.record_gap();
        }
    })
}

pub fn run_microphone(
    device_id: &str,
    settings: Arc<MicrophoneSettings>,
    test: Arc<MicrophoneTest>,
    mut feed: SourceFeed,
    mut test_feed: SourceFeed,
    context: &WorkerContext,
) -> Result<(), StreamError> {
    let client = devices::open(device_id)?.get_iaudioclient()?;
    let mut chain = MicrophoneChain::new(settings.clone());
    let mut deck = TestDeck::new(test, settings);
    read_packets(
        client,
        None,
        Some(MICROPHONE_STALL_LIMIT),
        context,
        |packet: &[Frame], has_gap| {
            chain.process(packet, |block| {
                feed.write(&block.frames);
                deck.observe_live(block);
            });
            deck.process(packet, |frames| test_feed.write(frames));
            if has_gap {
                feed.record_gap();
            }
        },
    )
}

fn read_packets<const CHANNELS: usize>(
    mut client: AudioClient,
    session: Option<GUID>,
    stall_limit: Option<Duration>,
    context: &WorkerContext,
    mut on_packet: impl FnMut(&[[f32; CHANNELS]], bool),
) -> Result<(), StreamError>
where
    [f32; CHANNELS]: bytemuck::Pod,
{
    let ready = initialize::<CHANNELS>(&mut client, Direction::Capture, session)?;
    let reader = client.get_audiocaptureclient()?;
    let mut buffer = vec![[0.0; CHANNELS]; MAX_PACKET];
    client.start_stream()?;

    let mut is_first = true;
    let mut last_packet = Instant::now();
    while !context.should_stop() {
        if stall_limit.is_none() {
            // Quem pode ficar calado conta como funcionando enquanto o Windows responde.
            context.pulse.beat();
        }
        let _ = ready.wait_for_event(POLL_MS);
        while reader.get_next_packet_size()?.unwrap_or(0) > 0 {
            let (count, info) = reader.read_from_device(as_bytes_mut(&mut buffer))?;
            let packet = &mut buffer[..count as usize];
            for sample in packet.iter_mut().flatten() {
                *sample = sanitize(*sample);
            }
            // O primeiro pacote sempre vem marcado, e nele não se perdeu nada.
            let has_gap = info.flags.data_discontinuity && !is_first;
            is_first = false;
            on_packet(packet, has_gap);
            last_packet = Instant::now();
            context.pulse.beat();
        }
        if stall_limit.is_some_and(|limit| last_packet.elapsed() > limit) {
            return Err(StreamError::stalled());
        }
    }
    client.stop_stream()?;
    Ok(())
}
