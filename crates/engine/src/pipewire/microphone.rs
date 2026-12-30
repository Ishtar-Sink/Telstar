//! Tratamento da voz fora da linha de tempo real do PipeWire, que é uma só para todos os fluxos: a
//! redução de ruído ocupa o processador por tempo demais para dividir essa linha com a saída.

use std::{
    sync::Arc,
    thread::{self, JoinHandle},
    time::Duration,
};

use rtrb::{Consumer, Producer, RingBuffer};

use crate::{
    frame::{milliseconds, Frame, SILENCE},
    graph::SourceFeed,
    microphone::{MicrophoneChain, MicrophoneSettings},
    microphone_test::{MicrophoneTest, TestDeck},
};

const CAPACITY: usize = milliseconds(250);
const PACKET: usize = milliseconds(10);
const IDLE_WAIT: Duration = Duration::from_millis(100);

/// Lado da linha de tempo real. Ao ser solto, a linha de tratamento termina.
pub struct VoiceWriter {
    ring: Option<Producer<Frame>>,
    treatment: Option<JoinHandle<()>>,
}

impl VoiceWriter {
    pub fn write(&mut self, frames: &[Frame]) {
        let Some(ring) = &mut self.ring else { return };
        // Com o tratamento atrasado, o excesso se perde e a voz volta sem acumular atraso.
        let count = frames.len().min(ring.slots());
        if let Ok(chunk) = ring.write_chunk_uninit(count) {
            chunk.fill_from_iter(frames[..count].iter().copied());
        }
        self.wake();
    }

    fn wake(&self) {
        if let Some(treatment) = &self.treatment {
            treatment.thread().unpark();
        }
    }
}

impl Drop for VoiceWriter {
    fn drop(&mut self) {
        self.ring.take();
        self.wake();
        if let Some(treatment) = self.treatment.take() {
            let _ = treatment.join();
        }
    }
}

pub fn treat(
    settings: Arc<MicrophoneSettings>,
    test: Arc<MicrophoneTest>,
    feed: SourceFeed,
    test_feed: SourceFeed,
) -> VoiceWriter {
    let (producer, consumer) = RingBuffer::new(CAPACITY);
    let treatment = thread::Builder::new()
        .name("telstar-microphone".into())
        .spawn(move || run(consumer, settings, test, feed, test_feed))
        .inspect_err(|error| tracing::error!(%error, "microfone sem linha de tratamento"));
    VoiceWriter { ring: Some(producer), treatment: treatment.ok() }
}

fn run(
    mut ring: Consumer<Frame>,
    settings: Arc<MicrophoneSettings>,
    test: Arc<MicrophoneTest>,
    mut feed: SourceFeed,
    mut test_feed: SourceFeed,
) {
    let mut chain = MicrophoneChain::new(settings.clone());
    let mut deck = TestDeck::new(test, settings);
    let mut packet = [SILENCE; PACKET];
    while !ring.is_abandoned() {
        let count = ring.slots().min(PACKET);
        let Some(chunk) = ring.read_chunk(count).ok().filter(|_| count > 0) else {
            thread::park_timeout(IDLE_WAIT);
            continue;
        };
        packet.iter_mut().zip(chunk).for_each(|(slot, frame)| *slot = frame);
        let packet = &packet[..count];
        chain.process(packet, |block| {
            feed.write(&block.frames);
            deck.observe_live(block);
        });
        deck.process(packet, |frames| test_feed.write(frames));
    }
}
