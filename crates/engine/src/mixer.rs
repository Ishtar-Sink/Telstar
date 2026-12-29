//! Soma das fontes de uma saída. Tudo aqui roda na linha de áudio: sem alocar, travar ou esperar.

use std::{sync::Arc, time::Instant};

use rtrb::{Consumer, Producer, PushError, RingBuffer};

use crate::{
    atomic::PeakMeter,
    dsp::{
        cue::{CuePlayer, CueTrigger},
        equalizer::EqualizerFilter,
        fade_in::FadeIn,
        leveler::Leveler,
        limiter::Limiter,
        smoothed_gain::SmoothedGain,
    },
    frame::{milliseconds, Frame, SILENCE},
    link::LinkReader,
    routing::{Output, SourceControl},
};

const MAX_INPUTS: usize = 128;
const MAX_BLOCK: usize = milliseconds(100);

/// Uma fonte vista por uma saída.
pub struct MixerInput {
    reader: LinkReader,
    control: Arc<SourceControl>,
    equalizer: EqualizerFilter,
    leveler: Leveler,
    gain: SmoothedGain,
}

impl MixerInput {
    pub fn new(reader: LinkReader, control: Arc<SourceControl>, output: Output) -> Self {
        let gain = SmoothedGain::new(control.gain(output));
        Self {
            reader,
            control,
            equalizer: EqualizerFilter::default(),
            leveler: Leveler::default(),
            gain,
        }
    }
}

/// Lado de controle: entrega fontes à mesa e recolhe as que acabaram, para que a memória delas
/// seja liberada fora da linha de áudio.
pub struct MixerPort {
    incoming: Producer<MixerInput>,
    finished: Consumer<MixerInput>,
}

impl MixerPort {
    /// Devolve `false` se a mesa está cheia.
    pub fn attach(&mut self, input: MixerInput) -> bool {
        self.incoming.push(input).is_ok()
    }

    pub fn discard_finished(&mut self) {
        while self.finished.pop().is_ok() {}
    }
}

pub struct OutputMixer {
    output: Output,
    inputs: Vec<MixerInput>,
    incoming: Consumer<MixerInput>,
    finished: Producer<MixerInput>,
    scratch: Vec<Frame>,
    limiter: Limiter,
    meter: Arc<PeakMeter>,
    cue: Option<(Arc<CueTrigger>, CuePlayer)>,
    /// Só na saída que o usuário ouve: na live e no microfone, cortaria o começo da fala.
    fade_in: Option<FadeIn>,
}

impl OutputMixer {
    pub fn new(output: Output, meter: Arc<PeakMeter>) -> (Self, MixerPort) {
        let (incoming_producer, incoming) = RingBuffer::new(MAX_INPUTS);
        let (finished, finished_consumer) = RingBuffer::new(MAX_INPUTS);
        let mixer = Self {
            output,
            inputs: Vec::with_capacity(MAX_INPUTS),
            incoming,
            finished,
            scratch: vec![SILENCE; MAX_BLOCK],
            limiter: Limiter::default(),
            meter,
            cue: None,
            fade_in: None,
        };
        (mixer, MixerPort { incoming: incoming_producer, finished: finished_consumer })
    }

    pub fn with_cue(mut self, trigger: Arc<CueTrigger>) -> Self {
        self.cue = Some((trigger, CuePlayer::default()));
        self
    }

    pub fn with_fade_in(mut self) -> Self {
        self.fade_in = Some(FadeIn::default());
        self
    }

    /// Avisa que o som vai começar num dispositivo recém-aberto.
    pub fn restart(&mut self) {
        if let Some(fade_in) = &mut self.fade_in {
            fade_in.restart();
        }
    }

    /// Preenche `block` com a mixagem pronta para o dispositivo.
    pub fn render(&mut self, block: &mut [Frame], now: Instant) {
        self.update_inputs();
        for part in block.chunks_mut(MAX_BLOCK) {
            part.fill(SILENCE);
            for input in &mut self.inputs {
                let scratch = &mut self.scratch[..part.len()];
                let peak = mix_input(input, self.output, scratch, part, now);
                input.control.peak(self.output).record(peak);
            }
            self.finish(part);
        }
    }

    /// Recebe fontes novas e separa as que acabaram. Também serve a uma mesa sem dispositivo.
    pub fn update_inputs(&mut self) {
        while self.inputs.len() < self.inputs.capacity() {
            let Ok(input) = self.incoming.pop() else { break };
            self.inputs.push(input);
        }
        for index in (0..self.inputs.len()).rev() {
            if self.inputs[index].reader.is_finished() {
                let input = self.inputs.swap_remove(index);
                if let Err(PushError::Full(input)) = self.finished.push(input) {
                    self.inputs.push(input);
                }
            }
        }
    }

    /// Esquece o som em andamento de fontes já encerradas quando não há quem as toque.
    pub fn drain_idle(&mut self) {
        self.update_inputs();
        let output = &mut self.scratch;
        let now = Instant::now();
        self.inputs
            .iter_mut()
            .filter(|input| input.reader.is_abandoned())
            .for_each(|input| input.reader.read(output, now));
        self.update_inputs();
    }

    fn finish(&mut self, part: &mut [Frame]) {
        // O pico do geral fica de fora do som de mudo, que não é programa.
        let peak = part.iter().flatten().fold(0f32, |peak, sample| peak.max(sample.abs()));
        self.meter.record(peak.min(1.0));
        if let Some((trigger, player)) = &mut self.cue {
            player.poll(trigger);
            if player.is_playing() {
                for frame in part.iter_mut() {
                    let cue = player.next_frame();
                    frame[0] += cue[0];
                    frame[1] += cue[1];
                }
            }
        }
        for frame in part.iter_mut() {
            *frame = self.limiter.process(*frame);
        }
        if let Some(fade_in) = &mut self.fade_in {
            fade_in.process(part);
        }
    }
}

/// Soma a fonte em `mix` e devolve o pico para a barra do canal, sem o volume geral.
fn mix_input(
    input: &mut MixerInput,
    output: Output,
    scratch: &mut [Frame],
    mix: &mut [Frame],
    now: Instant,
) -> f32 {
    input.reader.read(scratch, now);
    input.equalizer.process(scratch, &input.control.equalizer());
    // Antes do ganho: depois dele, desfaria o volume que o usuário escolheu.
    input.leveler.process(scratch, input.control.leveling());
    input.gain.set_target(input.control.gain(output));
    let mut peak = 0f32;
    for (sum, frame) in mix.iter_mut().zip(scratch) {
        let gain = input.gain.advance();
        let [left, right] = *frame;
        sum[0] += left * gain;
        sum[1] += right * gain;
        peak = peak.max(left.abs()).max(right.abs());
    }
    peak * input.control.meter_gain(output)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use telstar_core::MuteCue;

    use super::*;
    use crate::{
        allocation_guard::assert_no_allocation,
        link::{link, LinkWriter},
    };

    struct Bench {
        mixer: OutputMixer,
        port: MixerPort,
        meter: Arc<PeakMeter>,
        cue: Arc<CueTrigger>,
        now: Instant,
    }

    impl Bench {
        fn new() -> Self {
            let meter = Arc::new(PeakMeter::default());
            let cue = Arc::new(CueTrigger::default());
            let (mixer, port) = OutputMixer::new(Output::Monitor, meter.clone());
            Self { mixer: mixer.with_cue(cue.clone()), port, meter, cue, now: Instant::now() }
        }

        fn add(&mut self, gain: f32) -> (LinkWriter, Arc<SourceControl>) {
            let (writer, reader) = link();
            let control = Arc::new(SourceControl::default());
            control.set_gain(Output::Monitor, gain);
            control.set_meter_gain(Output::Monitor, gain);
            assert!(self.port.attach(MixerInput::new(reader, control.clone(), Output::Monitor)));
            (writer, control)
        }

        fn render(&mut self) -> Vec<Frame> {
            let mut block = vec![SILENCE; 480];
            self.now += Duration::from_millis(10);
            self.mixer.render(&mut block, self.now);
            block
        }

        fn run(&mut self, blocks: usize, feeds: &mut [(&mut LinkWriter, f32)]) -> Vec<Frame> {
            let mut last = Vec::new();
            for _ in 0..blocks {
                for (writer, level) in feeds.iter_mut() {
                    writer.write(&[[*level; 2]; 480], self.now);
                }
                last = self.render();
            }
            last
        }
    }

    #[test]
    fn sums_sources_with_their_gains_and_meters_after_the_gain() {
        let mut bench = Bench::new();
        let (mut first, first_control) = bench.add(0.5);
        let (mut second, _) = bench.add(0.25);
        let block = bench.run(20, &mut [(&mut first, 0.4), (&mut second, 0.4)]);
        assert!((block[479][0] - 0.3).abs() < 1e-3);
        assert!((first_control.peak(Output::Monitor).take() - 0.2).abs() < 1e-3);
        assert!((bench.meter.take() - 0.3).abs() < 1e-3);
    }

    #[test]
    fn a_silent_master_does_not_hide_the_source_from_its_meter() {
        let mut bench = Bench::new();
        let (mut writer, control) = bench.add(0.0);
        control.set_meter_gain(Output::Monitor, 0.5);
        let block = bench.run(20, &mut [(&mut writer, 0.4)]);
        assert_eq!(block[479][0], 0.0);
        assert!((control.peak(Output::Monitor).take() - 0.2).abs() < 1e-3);
        assert_eq!(bench.meter.take(), 0.0);
    }

    #[test]
    fn gain_changes_ramp_instead_of_jumping() {
        let mut bench = Bench::new();
        let (mut writer, control) = bench.add(1.0);
        bench.run(20, &mut [(&mut writer, 0.8)]);
        control.set_gain(Output::Monitor, 0.0);
        let block = bench.run(1, &mut [(&mut writer, 0.8)]);
        assert!(block.windows(2).all(|pair| (pair[1][0] - pair[0][0]).abs() < 0.01));
        assert_eq!(block[479][0], 0.0);
    }

    #[test]
    fn too_many_loud_sources_stay_inside_full_scale() {
        let mut bench = Bench::new();
        let (mut first, _) = bench.add(1.0);
        let (mut second, _) = bench.add(1.0);
        for _ in 0..20 {
            let block = bench.run(1, &mut [(&mut first, 0.9), (&mut second, 0.9)]);
            assert!(block.iter().flatten().all(|sample| sample.abs() <= 1.0));
        }
    }

    #[test]
    fn finished_sources_leave_through_the_port() {
        let mut bench = Bench::new();
        let (mut writer, control) = bench.add(1.0);
        bench.run(10, &mut [(&mut writer, 0.5)]);
        drop(writer);
        bench.run(20, &mut []);
        assert!(bench.mixer.inputs.is_empty());
        bench.port.discard_finished();
        assert_eq!(Arc::strong_count(&control), 1);
    }

    #[test]
    fn an_idle_mixer_lets_go_of_finished_sources() {
        let mut bench = Bench::new();
        let (mut writer, _) = bench.add(1.0);
        bench.mixer.drain_idle();
        writer.write(&[[0.5; 2]; 12_000], bench.now);
        drop(writer);
        (0..5).for_each(|_| bench.mixer.drain_idle());
        assert!(bench.mixer.inputs.is_empty());
    }

    #[test]
    fn the_cue_plays_over_silence_and_stays_out_of_the_meter() {
        let mut bench = Bench::new();
        bench.cue.play(MuteCue::Muted, 1.0);
        let block = bench.render();
        assert!(block.iter().any(|frame| frame[0].abs() > 0.05));
        assert_eq!(bench.meter.take(), 0.0);
    }

    #[test]
    fn the_audio_path_never_allocates() {
        let mut bench = Bench::new();
        let (mut writer, control) = bench.add(1.0);
        let packet = [[0.5; 2]; 480];
        let mut block = [SILENCE; 480];
        let mut now = bench.now;
        assert_no_allocation(|| {
            for round in 0..200 {
                if round % 10 != 0 {
                    writer.write(&packet, now);
                }
                control.set_gain(Output::Monitor, round as f32 / 200.0);
                if round == 50 {
                    bench.cue.play(MuteCue::Unmuted, 0.5);
                }
                now += Duration::from_millis(10);
                bench.mixer.render(&mut block, now);
            }
        });
        drop(writer);
        assert_no_allocation(|| (0..40).for_each(|_| bench.mixer.render(&mut block, now)));
        assert!(bench.mixer.inputs.is_empty());
    }
}
