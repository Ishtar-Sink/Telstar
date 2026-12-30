use std::{
    sync::{
        atomic::{AtomicU32, Ordering::Relaxed},
        Mutex, PoisonError,
    },
    time::{Duration, Instant},
};

use ::wasapi::Direction;
use windows_core::GUID;

use super::{
    devices,
    error::StreamError,
    format::{as_bytes, initialize},
    worker::{WorkerContext, POLL_MS},
};
use crate::{
    frame::{SAMPLE_RATE, SILENCE},
    mixer::OutputMixer,
    output_level::OutputLevel,
};

const STALL_LIMIT: Duration = Duration::from_secs(2);
/// O Windows mede períodos em unidades de 100 ns.
const UNITS_PER_SECOND: usize = 10_000_000;

/// Toca a mixagem no dispositivo até receber o pedido de parada.
pub fn run(
    device_id: &str,
    session: Option<GUID>,
    mixer: &Mutex<OutputMixer>,
    dry_outs: &AtomicU32,
    context: &WorkerContext,
    on_start: impl FnOnce(),
) -> Result<(), StreamError> {
    // Travada uma única vez, antes de o som começar: garante que o fluxo anterior já soltou a mesa.
    let mut mixer = mixer.lock().unwrap_or_else(PoisonError::into_inner);
    if context.should_stop() {
        return Ok(());
    }
    let mut client = devices::open(device_id)?.get_iaudioclient()?;
    let ready = initialize::<2>(&mut client, Direction::Render, session)?;
    let renderer = client.get_audiorenderclient()?;
    let mut block = vec![SILENCE; client.get_buffer_size()? as usize];
    let (period, _) = client.get_device_period()?;
    let period = (period as usize * SAMPLE_RATE).div_ceil(UNITS_PER_SECOND);
    let mut level = OutputLevel::new(period, block.len());
    renderer.write_to_device(as_bytes(&block[..level.missing(0)]), None)?;
    mixer.restart();
    on_start();
    client.start_stream()?;

    let mut last_delivery = Instant::now();
    while !context.should_stop() {
        // O tempo esgotado só serve para conferir a parada; o nível do dispositivo diz se há o que fazer.
        let _ = ready.wait_for_event(POLL_MS);
        let queued = client.get_current_padding()? as usize;
        if queued == 0 && context.pulse.has_beaten() {
            dry_outs.fetch_add(1, Relaxed);
            level.grow();
        }
        let missing = level.missing(queued);
        if missing == 0 {
            if last_delivery.elapsed() > STALL_LIMIT {
                return Err(StreamError::stalled());
            }
            continue;
        }
        let block = &mut block[..missing];
        mixer.render(block, Instant::now());
        renderer.write_to_device(as_bytes(block), None)?;
        last_delivery = Instant::now();
        context.pulse.beat();
    }
    client.stop_stream()?;
    Ok(())
}
