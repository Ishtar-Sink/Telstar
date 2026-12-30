use std::{
    error::Error,
    process::{Child, Command, Stdio},
    time::Duration,
};

use crate::{
    analysis::{delays, GlitchDetector, OnsetDetector},
    engine_process::TEST_GAIN,
    loopback::Loopback,
    signal_process::AMPLITUDE,
};

const TONES: [f64; 2] = [440.0, 1_000.0];
const SETTLING: Duration = Duration::from_secs(4);
const LATENCY_TEST: Duration = Duration::from_secs(10);
const MAX_LATENCY_MS: f64 = 75.0;
const SURROUND_TEST: Duration = Duration::from_secs(5);

/// Processo auxiliar que nunca sobrevive ao teste.
struct Helper(Child);

impl Helper {
    fn spawn(arguments: &[&str]) -> Result<Self, Box<dyn Error>> {
        let program = std::env::current_exe()?;
        Ok(Self(Command::new(program).args(arguments).stdin(Stdio::piped()).spawn()?))
    }

    fn id(&self) -> u32 {
        self.0.id()
    }

    /// Fecha a entrada padrão e espera o encerramento normal.
    fn finish(mut self) -> Result<(), Box<dyn Error>> {
        drop(self.0.stdin.take());
        let status = self.0.wait()?;
        status.success().then_some(()).ok_or_else(|| format!("auxiliar falhou: {status}").into())
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub fn run(
    sink: &str,
    output: &str,
    seconds: u64,
    microphone: Option<&str>,
) -> Result<(), Box<dyn Error>> {
    let mut arguments = vec!["engine", sink, output];
    arguments.extend(microphone);
    let engine = Helper::spawn(&arguments)?;
    std::thread::sleep(Duration::from_secs(3));

    let glitches = measure_glitches(&engine, sink, Duration::from_secs(seconds));
    let latency = measure_latency(&engine, sink);
    let surround = measure_surround(&engine, sink);
    engine.finish()?;
    glitches?;
    latency?;
    surround?;
    println!("RESULTADO: passou");
    Ok(())
}

fn measure_glitches(engine: &Helper, sink: &str, duration: Duration) -> Result<(), Box<dyn Error>> {
    let tones = TONES
        .iter()
        .map(|frequency| Helper::spawn(&["tone", sink, &frequency.to_string()]))
        .collect::<Result<Vec<_>, _>>()?;
    std::thread::sleep(SETTLING);
    let detector = GlitchDetector::new(&TONES, AMPLITUDE * TEST_GAIN);
    let listen = |process, detector| {
        Loopback::start(process, 0, detector, |detector: &mut GlitchDetector, packet| {
            detector.push(&packet);
        })
    };
    // Cada tom também é conferido na origem: uma falha que já nasce nele não é do motor.
    let originals: Vec<_> = tones
        .iter()
        .zip(TONES)
        .map(|(tone, frequency)| listen(tone.id(), GlitchDetector::new(&[frequency], AMPLITUDE)))
        .collect();
    let loopback = listen(engine.id(), detector);
    std::thread::sleep(duration);
    let result = loopback.finish()?;

    println!("--- continuidade ---");
    println!("som analisado: {:.1} s", result.samples as f64 / 48_000.0);
    println!("falhas: {} em {:.3?} s", result.glitches, result.glitch_times);
    println!("pior resíduo: {:.5} da amplitude do tom", result.worst_residual);
    println!("descontinuidades na captura de conferência: {}", result.discontinuities);
    for (original, frequency) in originals.into_iter().zip(TONES) {
        let original = original.finish()?;
        println!(
            "na origem, {frequency} Hz: {} falhas em {:.3?} s",
            original.glitches, original.glitch_times
        );
    }
    let levels = result.level_ranges();
    for (frequency, (lowest, highest)) in TONES.iter().zip(&levels) {
        println!("nível de {frequency} Hz: {lowest:.4} a {highest:.4} do esperado");
    }

    let is_level_right = |(lowest, highest): &(f64, f64)| *lowest > 0.97 && *highest < 1.03;
    if result.samples as f64 / 48_000.0 < duration.as_secs_f64() * 0.95 {
        return Err("faltou som na saída do motor".into());
    }
    if result.glitches > 0 || !levels.iter().all(is_level_right) {
        return Err("a saída do motor tem falhas ou nível errado".into());
    }
    Ok(())
}

fn measure_latency(engine: &Helper, sink: &str) -> Result<(), Box<dyn Error>> {
    let pulses = Helper::spawn(&["pulse", sink])?;
    let listen = |process, amplitude| {
        let detector = OnsetDetector::new(amplitude);
        Loopback::start(process, 0, detector, |detector, packet| detector.push(&packet))
    };
    std::thread::sleep(Duration::from_secs(2));
    let original = listen(pulses.id(), AMPLITUDE);
    let output = listen(engine.id(), AMPLITUDE * TEST_GAIN);
    std::thread::sleep(LATENCY_TEST);
    let delays = delays(&original.finish()?, &output.finish()?);

    println!("--- atraso do motor, da saída do programa à entrega ao dispositivo ---");
    let (Some(lowest), Some(highest)) = (delays.first(), delays.last()) else {
        return Err("nenhum pulso chegou à saída".into());
    };
    let median = delays[delays.len() / 2];
    println!("{} pulsos: {lowest:.1} / {median:.1} / {highest:.1} ms", delays.len());
    if *highest > MAX_LATENCY_MS {
        return Err("atraso acima do limite".into());
    }
    Ok(())
}

/// O som de trás à esquerda precisa chegar às duas orelhas, e mais forte na esquerda.
fn measure_surround(engine: &Helper, sink: &str) -> Result<(), Box<dyn Error>> {
    let frequency = 1_000.0;
    let rear = Helper::spawn(&["rear-left", sink, &frequency.to_string()])?;
    std::thread::sleep(SETTLING);
    let listen = |process, channel, amplitude| {
        let detector = GlitchDetector::new(&[frequency], amplitude);
        Loopback::start(process, channel, detector, |detector: &mut GlitchDetector, packet| {
            detector.push(&packet);
        })
    };
    let original = listen(rear.id(), 4, AMPLITUDE);
    let ears = [0, 1].map(|ear| listen(engine.id(), ear, AMPLITUDE * TEST_GAIN));
    std::thread::sleep(SURROUND_TEST);
    let level = |loopback: Loopback<GlitchDetector>| {
        Ok::<_, Box<dyn Error>>(loopback.finish()?.level_ranges()[0].0)
    };
    let original = level(original)?;
    let [left, right] = ears.map(level);
    let (left, right) = (left?, right?);

    println!("--- surround em fones ---");
    println!("na origem, atrás à esquerda: {original:.3}");
    println!("orelha esquerda {left:.3}, orelha direita {right:.3}");
    if original < 0.5 {
        println!("entrada sem 7.1: surround não medido");
        return Ok(());
    }
    if left < right * 1.8 || right < 0.1 {
        return Err("o som de trás não chegou às orelhas como esperado".into());
    }
    Ok(())
}
