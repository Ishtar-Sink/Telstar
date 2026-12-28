//! Ligação entre uma fonte e uma saída que rodam em relógios diferentes.
//!
//! Cada lado tem o próprio cristal, então a fila entre eles enche ou esvazia devagar. O leitor
//! mede essa fila e lê um tiquinho mais rápido ou mais devagar para mantê-la no alvo.
//!
//! O som chega em pacotes, e o instante da leitura desliza entre dois deles. Por isso a medida
//! soma à fila o tempo desde o último pacote: sem isso, o atraso variaria um pacote inteiro.

use std::{
    sync::{
        atomic::{AtomicU32, AtomicU64, Ordering::Relaxed},
        Arc,
    },
    time::Instant,
};

use rtrb::{Consumer, Producer, RingBuffer};

use crate::{
    atomic::AtomicF32,
    dsp::{
        crossfade::Crossfade,
        resampler::{Resampler, TAPS},
    },
    frame::{milliseconds, Frame, SAMPLE_RATE, SILENCE},
};

const CAPACITY: usize = milliseconds(250);
/// Tamanho dos pacotes que o Windows entrega em modo compartilhado.
const PACKET: usize = milliseconds(10);
/// Espera de cada som na fila. O mínimo teórico é um pacote mais um bloco de leitura; o resto
/// cobre atrasos de entrega.
const INITIAL_TARGET: usize = milliseconds(24);
const MAX_TARGET: usize = milliseconds(60);
const TARGET_INCREMENT: usize = milliseconds(5);
/// Espera exigida além do bloco lido, para blocos maiores que o comum.
const BLOCK_MARGIN: usize = PACKET + milliseconds(4);
/// Acima do alvo mais isto, o atraso já incomoda e vale mais pular som.
const MAX_EXCESS: usize = milliseconds(50);
/// Falta mais curta que isto é atraso de entrega; mais longa, o programa parou de tocar.
const STALL_LIMIT: usize = milliseconds(200);

pub fn link() -> (LinkWriter, LinkReader) {
    let (producer, consumer) = RingBuffer::new(CAPACITY);
    let arrival = Arc::new(Arrival::new());
    (LinkWriter { ring: producer, arrival: arrival.clone() }, LinkReader::new(consumer, arrival))
}

/// Instante do último pacote, visto pelos dois lados.
struct Arrival {
    epoch: Instant,
    microseconds: AtomicU64,
}

impl Arrival {
    fn new() -> Self {
        Self { epoch: Instant::now(), microseconds: AtomicU64::new(0) }
    }

    fn record(&self, now: Instant) {
        self.microseconds.store(self.since_epoch(now), Relaxed);
    }

    /// Quadros que a fonte já tocou depois do último pacote. Mais que um pacote significa atraso
    /// ou pausa, e aí não dá para supor que ela continuou.
    fn frames_since(&self, now: Instant) -> usize {
        let elapsed = self.since_epoch(now).saturating_sub(self.microseconds.load(Relaxed));
        (elapsed as usize).saturating_mul(SAMPLE_RATE).div_euclid(1_000_000).min(PACKET)
    }

    fn since_epoch(&self, now: Instant) -> u64 {
        now.saturating_duration_since(self.epoch).as_micros() as u64
    }
}

/// Números para diagnóstico, escritos pela linha de áudio.
#[derive(Debug, Default)]
pub struct LinkStats {
    underruns: AtomicU32,
    skips: AtomicU32,
    fill: AtomicF32,
}

impl LinkStats {
    /// Faltas de som com a fonte ainda tocando.
    pub fn underruns(&self) -> u32 {
        self.underruns.load(Relaxed)
    }

    /// Vezes em que o excesso acumulado foi descartado.
    pub fn skips(&self) -> u32 {
        self.skips.load(Relaxed)
    }

    /// Atraso médio desta ligação.
    pub fn latency_ms(&self) -> f32 {
        self.fill.load() * 1000.0 / SAMPLE_RATE as f32
    }
}

pub struct LinkWriter {
    ring: Producer<Frame>,
    arrival: Arc<Arrival>,
}

impl LinkWriter {
    /// Entrega o que couber. Com a saída parada a fila enche, e o leitor descarta o excesso quando
    /// voltar.
    pub fn write(&mut self, frames: &[Frame], now: Instant) {
        let count = frames.len().min(self.ring.slots());
        if let Ok(chunk) = self.ring.write_chunk_uninit(count) {
            chunk.fill_from_iter(frames[..count].iter().copied());
        }
        self.arrival.record(now);
    }
}

#[derive(Debug, PartialEq)]
enum Phase {
    /// Junta som até o alvo; conta os quadros de silêncio já emitidos.
    Buffering {
        silence: usize,
    },
    Playing,
}

pub struct LinkReader {
    ring: Consumer<Frame>,
    arrival: Arc<Arrival>,
    resampler: Resampler,
    clock: ClockMatcher,
    fade: Crossfade,
    phase: Phase,
    target: usize,
    stats: Arc<LinkStats>,
}

impl LinkReader {
    fn new(ring: Consumer<Frame>, arrival: Arc<Arrival>) -> Self {
        Self {
            ring,
            arrival,
            resampler: Resampler::default(),
            clock: ClockMatcher::default(),
            fade: Crossfade::default(),
            phase: Phase::Buffering { silence: STALL_LIMIT },
            target: INITIAL_TARGET,
            stats: Arc::default(),
        }
    }

    pub fn stats(&self) -> Arc<LinkStats> {
        self.stats.clone()
    }

    /// A fonte acabou; pode restar som na fila.
    pub fn is_abandoned(&self) -> bool {
        self.ring.is_abandoned()
    }

    /// A fonte acabou e tudo o que ela deixou já tocou.
    pub fn is_finished(&self) -> bool {
        self.is_abandoned() && !self.fade.is_active() && self.phase != Phase::Playing
    }

    /// Preenche `output` por inteiro, com silêncio onde não há som.
    pub fn read(&mut self, output: &mut [Frame], now: Instant) {
        let target = self.target.max(output.len() + BLOCK_MARGIN);
        let in_transit = self.arrival.frames_since(now);
        self.prepare(target, in_transit);
        let step = match self.phase {
            Phase::Playing => self.clock.step(self.ring.slots() + in_transit, target, output.len()),
            Phase::Buffering { .. } => 1.0,
        };
        self.stats.fill.store(self.clock.average);
        for frame in output {
            let next = self.next_frame(step);
            *frame = self.fade.process(next);
        }
    }

    fn prepare(&mut self, target: usize, in_transit: usize) {
        let wait = self.ring.slots() + in_transit;
        match self.phase {
            Phase::Buffering { silence } if wait >= target + TAPS => {
                if silence < STALL_LIMIT {
                    self.stats.underruns.fetch_add(1, Relaxed);
                    self.target = (self.target + TARGET_INCREMENT).min(MAX_TARGET);
                }
                self.phase = Phase::Playing;
                self.jump_to(target, in_transit);
            }
            Phase::Playing if wait > target + MAX_EXCESS => {
                self.stats.skips.fetch_add(1, Relaxed);
                self.jump_to(target, in_transit);
            }
            _ => {}
        }
    }

    /// Descarta o que passa do alvo e emenda o som no ponto novo.
    fn jump_to(&mut self, target: usize, in_transit: usize) {
        let excess = (self.ring.slots() + in_transit).saturating_sub(target + TAPS);
        if let Ok(chunk) = self.ring.read_chunk(excess) {
            chunk.commit_all();
        }
        // Sem o histórico cheio, o filtro começaria com um degrau que a emenda não cobre.
        for _ in 0..TAPS {
            self.resampler.push(self.ring.pop().unwrap_or(SILENCE));
        }
        self.clock.reset(self.ring.slots() + in_transit);
        self.fade.begin();
    }

    fn next_frame(&mut self, step: f64) -> Frame {
        if self.phase == Phase::Playing {
            let ring = &mut self.ring;
            if let Some(frame) = self.resampler.next(step, || ring.pop().ok()) {
                return frame;
            }
            self.phase = Phase::Buffering { silence: 0 };
            self.fade.begin();
        }
        if let Phase::Buffering { silence } = &mut self.phase {
            *silence = silence.saturating_add(1);
        }
        SILENCE
    }
}

/// Decide a velocidade de leitura a partir da espera na fila.
///
/// As constantes são lentas de propósito: reagir a cada pacote atrasado viraria variação audível de
/// afinação.
#[derive(Debug, Default)]
struct ClockMatcher {
    average: f32,
}

impl ClockMatcher {
    const AVERAGING_FRAMES: f32 = 2.0 * SAMPLE_RATE as f32;
    const CORRECTION_PER_FRAME: f32 = 4e-6;
    const MAX_CORRECTION: f32 = 0.005;

    fn reset(&mut self, wait: usize) {
        self.average = wait as f32;
    }

    fn step(&mut self, wait: usize, target: usize, block: usize) -> f64 {
        let weight = (block as f32 / Self::AVERAGING_FRAMES).min(1.0);
        self.average += (wait as f32 - self.average) * weight;
        let correction = (self.average - target as f32) * Self::CORRECTION_PER_FRAME;
        1.0 + f64::from(correction.clamp(-Self::MAX_CORRECTION, Self::MAX_CORRECTION))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    /// Fonte e saída em relógios próprios, com atrasos de entrega que variam.
    struct Simulation {
        writer: LinkWriter,
        reader: LinkReader,
        start: Instant,
        now: f64,
        written: usize,
        output: Vec<f32>,
        noise: u32,
    }

    impl Simulation {
        fn new() -> Self {
            let (writer, reader) = link();
            let start = Instant::now();
            Self { writer, reader, start, now: 0.0, written: 0, output: Vec::new(), noise: 1 }
        }

        fn jitter(&mut self, limit: f64) -> f64 {
            self.noise = self.noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            f64::from(self.noise >> 8) / f64::from(1 << 24) * limit
        }

        fn instant(&self) -> Instant {
            self.start + Duration::from_secs_f64(self.now)
        }

        /// Um pacote chega no meio do intervalo entre duas leituras.
        fn exchange(&mut self) {
            self.now += 0.005;
            self.write_packet();
            self.now += 0.005;
            self.read_block(PACKET);
        }

        /// A saída continua, mas a fonte não entrega nada.
        fn starve(&mut self, blocks: usize) {
            for _ in 0..blocks {
                self.now += 0.01;
                self.read_block(PACKET);
            }
        }

        fn write_packet(&mut self) {
            let start = self.written;
            let packet: Vec<Frame> = (start..start + PACKET)
                .map(|index| [0.5 * (std::f64::consts::TAU * index as f64 / 100.0).sin() as f32; 2])
                .collect();
            let now = self.instant();
            self.writer.write(&packet, now);
            self.written += PACKET;
        }

        fn read_block(&mut self, length: usize) {
            let mut block = vec![SILENCE; length];
            let now = self.instant();
            self.reader.read(&mut block, now);
            self.output.extend(block.iter().map(|frame| frame[0]));
        }

        /// `skew` em partes por milhão da fonte sobre a saída. Devolve a menor e a maior fila
        /// média vistas depois do aquecimento.
        fn run(&mut self, seconds: f64, skew: f64, jitter: f64) -> (f32, f32) {
            let write_period = PACKET as f64 / SAMPLE_RATE as f64 / (1.0 + skew * 1e-6);
            let read_period = PACKET as f64 / SAMPLE_RATE as f64;
            let (mut writes, mut reads) = (0u64, 0u64);
            let (mut write_at, mut read_at) = (0f64, 0.004f64);
            let (mut lowest, mut highest) = (f32::MAX, 0f32);
            while read_at < seconds {
                self.now = write_at.min(read_at).max(self.now);
                if write_at <= read_at {
                    self.write_packet();
                    writes += 1;
                    write_at = writes as f64 * write_period + self.jitter(jitter);
                } else {
                    self.read_block(PACKET);
                    reads += 1;
                    read_at = 0.004 + reads as f64 * read_period + self.jitter(jitter);
                    if read_at > 5.0 {
                        lowest = lowest.min(self.reader.stats.latency_ms());
                        highest = highest.max(self.reader.stats.latency_ms());
                    }
                }
            }
            (lowest, highest)
        }

        fn largest_step(&self) -> f32 {
            self.output.windows(2).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0, f32::max)
        }
    }

    /// Passo máximo da própria senoide de teste, com folga para a emenda.
    const CLICK: f32 = 0.5 * std::f32::consts::TAU / 100.0 * 1.3;

    #[test]
    fn skewed_clocks_never_underrun_and_keep_latency_bounded() {
        for skew in [-200.0, 0.0, 200.0] {
            let mut simulation = Simulation::new();
            let (lowest, highest) = simulation.run(600.0, skew, 0.003);
            let stats = &simulation.reader.stats;
            assert_eq!((stats.underruns(), stats.skips()), (0, 0), "desvio {skew}");
            assert!(lowest > 21.0 && highest < 27.0, "desvio {skew}: {lowest}..{highest} ms");
            assert!(simulation.largest_step() < CLICK, "desvio {skew}");
        }
    }

    #[test]
    fn a_stall_fades_out_and_back_without_clicks_and_adds_margin() {
        let mut simulation = Simulation::new();
        simulation.run(2.0, 0.0, 0.0);
        let target = simulation.reader.target;
        simulation.starve(8);
        for _ in 0..50 {
            simulation.exchange();
        }
        assert_eq!(simulation.reader.stats.underruns(), 1);
        assert_eq!(simulation.reader.target, target + TARGET_INCREMENT);
        assert_eq!(simulation.reader.phase, Phase::Playing);
        assert!(simulation.largest_step() < CLICK);
    }

    #[test]
    fn a_paused_source_is_not_an_underrun() {
        let mut simulation = Simulation::new();
        simulation.run(1.0, 0.0, 0.0);
        simulation.starve(100);
        assert!(simulation.output.ends_with(&[0.0; PACKET]));
        for _ in 0..20 {
            simulation.exchange();
        }
        assert_eq!(simulation.reader.stats.underruns(), 0);
        assert_eq!(simulation.reader.phase, Phase::Playing);
        assert!(simulation.largest_step() < CLICK);
    }

    #[test]
    fn excess_is_dropped_without_clicks() {
        let mut simulation = Simulation::new();
        simulation.run(1.0, 0.0, 0.0);
        (0..15).for_each(|_| simulation.write_packet());
        simulation.starve(1);
        assert_eq!(simulation.reader.stats.skips(), 1);
        assert!(simulation.reader.ring.slots() <= INITIAL_TARGET);
        simulation.starve(1);
        assert!(simulation.largest_step() < CLICK);
    }

    #[test]
    fn large_blocks_raise_the_target() {
        let mut simulation = Simulation::new();
        for _ in 0..500 {
            simulation.now += 0.04;
            (0..4).for_each(|_| simulation.write_packet());
            simulation.read_block(PACKET * 4);
        }
        assert_eq!(simulation.reader.stats.underruns(), 0);
        assert!(simulation.output.len() > 48_000);
    }

    #[test]
    fn finishes_after_the_source_is_gone_and_the_tail_played() {
        let Simulation { mut writer, mut reader, start: now, .. } = Simulation::new();
        writer.write(&[[0.1; 2]; 2000], now);
        drop(writer);
        let mut block = [SILENCE; PACKET];
        reader.read(&mut block, now);
        assert!(!reader.is_finished());
        (0..6).for_each(|_| reader.read(&mut block, now));
        assert!(reader.is_finished());
    }
}
