use std::{
    error::Error,
    thread::sleep,
    time::{Duration, Instant},
};

use telstar_core::{AudioEngine, DeviceRole, Level, Mix, MixerState, StreamHealth, MASTER};
use telstar_engine::PipewireEngine;

use crate::{
    server::{Process, Server, Source},
    signal::{write_pulses, write_tone, Recording},
};

type Outcome<T> = Result<T, Box<dyn Error>>;

const AMPLITUDE: f64 = 0.4;
const GAME: f64 = 300.0;
const BROWSER: f64 = 900.0;
const CALL: f64 = 1_500.0;
const VOICE: f64 = 2_100.0;
const TONES: [(&str, f64); 4] =
    [("game", GAME), ("browser", BROWSER), ("call", CALL), ("voice", VOICE)];
/// Quanto o nível medido pode fugir do esperado, em relação à amplitude do tom.
const TOLERANCE: f64 = 0.005;
/// A partir daqui, um trecho conta como fora do nível.
const DISTURBANCE: f64 = 0.03;
const OPENINGS: usize = 5;
const SOUND_SECONDS: u32 = 180;

pub fn run() -> Outcome<()> {
    let mut proof = Proof { server: Server::start()?, failures: 0 };
    proof.run()?;
    if proof.failures > 0 {
        return Err(format!("{} conferências falharam", proof.failures).into());
    }
    println!("\nTudo certo.");
    Ok(())
}

struct Proof {
    server: Server,
    failures: usize,
}

impl Proof {
    fn run(&mut self) -> Outcome<()> {
        for (name, frequency) in TONES {
            write_tone(&self.wav(name), frequency, AMPLITUDE, SOUND_SECONDS)?;
        }
        write_pulses(&self.wav("pulses"), AMPLITUDE, SOUND_SECONDS)?;
        self.server.add_output("headset")?;
        // Um tom que não passa pelo motor mostra o que é falha da máquina.
        self.server.add_output("control")?;
        let _control = self.server.play("control-player", "control", &self.wav("game"))?;
        let voice = self.server.add_microphone("microphone", &self.wav("voice"))?;

        println!("# Dispositivos");
        let engine = PipewireEngine::start()?;
        for device in engine.devices()? {
            println!("  {:?} {} ({})", device.direction, device.id, device.name);
        }
        let is_created = self.server.node_id("telstar.sink")?.is_some();
        self.check("nada é criado antes de ter função", !is_created);
        let state = state();
        engine.sync(&state);
        self.wait_healthy(&engine, "todos os papéis ativos")?;

        println!("\n# Mixagens independentes");
        let game = self.server.play("game", "telstar.sink", &self.wav("game"))?;
        let browser = self.server.play("browser", "telstar.sink", &self.wav("browser"))?;
        let call = self.server.play("call", "telstar.calls", &self.wav("call"))?;
        sleep(Duration::from_secs(2));
        for application in engine.applications() {
            println!("  {application:?}");
        }
        self.measure_mixes(&engine, &state, 6)?;

        println!("\n# Volume e mudo ao vivo");
        let mut changed = state.clone();
        level(&mut changed, "game", Mix::Monitor).set_volume(0.3);
        level(&mut changed, "media", Mix::Stream).muted = true;
        engine.sync(&changed);
        sleep(Duration::from_millis(300));
        self.measure_mixes(&engine, &changed, 3)?;
        engine.sync(&state);

        for program in [game, browser, call] {
            program.finish()?;
        }
        self.measure_latency()?;
        let programs =
            ["game", "browser"].map(|name| self.server.play(name, "telstar.sink", &self.wav(name)));
        self.lose_device(&engine, &state)?;

        drop((programs, voice));
        self.restart_server(&engine, &state)?;

        println!("\n# Encerramento");
        let mut without_sink = state.clone();
        without_sink.devices.sink = None;
        engine.sync(&without_sink);
        sleep(Duration::from_millis(500));
        self.expect_node("telstar.sink", false, "sem função")?;
        engine.sync(&state);
        sleep(Duration::from_millis(500));
        self.expect_node("telstar.sink", true, "com a função de volta")?;
        let closing = Instant::now();
        drop(engine);
        println!("  motor fechado em {:?}", closing.elapsed());
        sleep(Duration::from_millis(300));
        for name in ["telstar.live", "telstar.microphone", "telstar.calls"] {
            self.expect_node(name, false, "com o motor fechado")?;
        }
        // Segura os programas até o vigia baixar o volume da saída física.
        self.expect_node("telstar.sink", true, "com o motor fechado")?;
        Ok(())
    }

    /// Grava as saídas ao mesmo tempo e compara cada tom com o ganho pedido.
    fn measure_mixes(
        &mut self,
        engine: &PipewireEngine,
        state: &MixerState,
        seconds: u64,
    ) -> Outcome<()> {
        let files = ["heard", "live", "treated", "control"].map(|name| self.wav(name));
        let sources = [
            Source::Output("headset"),
            Source::Input("telstar.live"),
            Source::Input("telstar.microphone"),
            Source::Output("control"),
        ];
        let recorders: Vec<Process> = sources
            .into_iter()
            .zip(&files)
            .zip(["headphones", "obs", "discord", "control-recorder"])
            .map(|((source, file), name)| self.server.record(name, source, file))
            .collect::<Outcome<_>>()?;
        let (processor, start) = (processor_time()?, Instant::now());
        sleep(Duration::from_secs(seconds));
        let usage = (processor_time()? - processor) / start.elapsed().as_secs_f64();
        recorders.into_iter().try_for_each(Process::finish)?;

        let gain = |channel: &str, mix| {
            let channel = state.channel(channel).expect("canal do estado padrão");
            f64::from(state.gain(channel, mix))
        };
        let expected = [Mix::Monitor, Mix::Stream]
            .map(|mix| ["game", "media", "chat", "mic"].map(|channel| gain(channel, mix)));
        let voice_only = [0.0, 0.0, 0.0, 1.0];
        for ((name, file), gains) in ["ouvida", "Live", "microfone"].iter().zip(&files).zip([
            expected[0],
            expected[1],
            voice_only,
        ]) {
            let recording = Recording::read(file)?;
            println!("  {name}: {:.1} s gravados", recording.seconds());
            for ((tone, frequency), gain) in TONES.into_iter().zip(gains) {
                let level = recording.level(frequency) / AMPLITUDE;
                let disturbed =
                    recording.disturbed_ms(frequency, gain * AMPLITUDE, DISTURBANCE * AMPLITUDE);
                self.check(
                    &format!(
                        "{name}, {tone}: esperado {gain:.3}, medido {level:.3}, {disturbed} ms fora"
                    ),
                    (level - gain).abs() <= TOLERANCE,
                );
            }
        }
        let control = Recording::read(&files[3])?;
        println!(
            "  sem o motor: {} ms fora",
            control.disturbed_ms(GAME, AMPLITUDE, DISTURBANCE * AMPLITUDE)
        );
        let diagnostics = engine.diagnostics();
        let links = &diagnostics.links;
        let latency = links.iter().map(|link| link.latency_ms).fold(0.0, f32::max);
        println!(
            "  {} ligações: {} faltas, {} saltos, até {latency:.1} ms na fila; {:.1}% de um núcleo",
            links.len(),
            links.iter().map(|link| link.underruns).sum::<u32>(),
            links.iter().map(|link| link.skips).sum::<u32>(),
            usage * 100.0,
        );
        Ok(())
    }

    /// Num só gravador, a entrada dos programas e a saída ficam no mesmo relógio.
    fn measure_latency(&mut self) -> Outcome<()> {
        println!("\n# Do programa ao fone");
        let file = self.wav("latency");
        let recorder = self.server.record("latency", Source::Unlinked, &file)?;
        self.server.link("telstar.sink:monitor_FL", "latency:input_FL")?;
        self.server.link("headset:monitor_FL", "latency:input_FR")?;
        sleep(Duration::from_secs(1));
        for _ in 0..OPENINGS {
            let game = self.server.play("game", "telstar.sink", &self.wav("game"))?;
            sleep(Duration::from_secs(1));
            game.finish()?;
            sleep(Duration::from_millis(300));
        }
        recorder.finish()?;
        let openings = Recording::read(&file)?.delays([0.05, 0.03]);
        self.print_delays("começo do som perdido ou atrasado", &openings, OPENINGS);

        let player = self.server.play("game", "telstar.sink", &self.wav("pulses"))?;
        sleep(Duration::from_secs(1));
        let recorder = self.server.record("latency", Source::Unlinked, &file)?;
        self.server.link("telstar.sink:monitor_FL", "latency:input_FL")?;
        self.server.link("headset:monitor_FL", "latency:input_FR")?;
        sleep(Duration::from_secs(10));
        recorder.finish()?;
        player.finish()?;
        let delays = Recording::read(&file)?.delays([0.2, 0.15]);
        self.print_delays("atraso", &delays, 15);
        Ok(())
    }

    fn print_delays(&mut self, what: &str, delays: &[f64], at_least: usize) {
        let text = match (delays.first(), delays.get(delays.len() / 2), delays.last()) {
            (Some(lowest), Some(median), Some(highest)) => {
                format!("{lowest:.1} a {highest:.1} ms, mediana {median:.1} ms")
            }
            _ => "nada medido".into(),
        };
        self.check(&format!("{what}: {text}, {} vezes", delays.len()), delays.len() >= at_least);
    }

    fn lose_device(&mut self, engine: &PipewireEngine, state: &MixerState) -> Outcome<()> {
        println!("\n# Fone desligado e religado");
        self.server.remove_node("headset")?;
        sleep(Duration::from_millis(500));
        for stream in engine.status().streams {
            let wanted = if stream.role == DeviceRole::Monitor {
                stream.health == StreamHealth::Failed
            } else {
                stream.health == StreamHealth::Running
            };
            self.check(&format!("{:?}: {:?}", stream.role, stream.health), wanted);
        }
        self.server.add_output("headset")?;
        self.wait_healthy(engine, "fone de volta")?;
        let call = self.server.play("call", "telstar.calls", &self.wav("call"))?;
        sleep(Duration::from_secs(1));
        self.measure_mixes(engine, state, 3)?;
        call.finish()
    }

    fn restart_server(&mut self, engine: &PipewireEngine, state: &MixerState) -> Outcome<()> {
        println!("\n# PipeWire reiniciado");
        self.server.stop();
        sleep(Duration::from_secs(2));
        self.check("sem servidor, a lista de dispositivos falha", engine.devices().is_err());
        let is_reported =
            engine.status().streams.iter().all(|stream| stream.health == StreamHealth::Failed);
        self.check("todos os papéis acusam a falha", is_reported);
        self.server.resume()?;
        self.server.add_output("headset")?;
        self.server.add_output("control")?;
        let _control = self.server.play("control-player", "control", &self.wav("game"))?;
        let _voice = self.server.add_microphone("microphone", &self.wav("voice"))?;
        self.wait_healthy(engine, "motor religado")?;
        let _programs =
            [("game", "sink"), ("browser", "sink"), ("call", "calls")].map(|(name, device)| {
                self.server.play(name, &format!("telstar.{device}"), &self.wav(name))
            });
        sleep(Duration::from_secs(2));
        self.measure_mixes(engine, state, 4)
    }

    fn wait_healthy(&mut self, engine: &PipewireEngine, what: &str) -> Outcome<()> {
        let start = Instant::now();
        let is_healthy = || {
            let streams = engine.status().streams;
            !streams.is_empty()
                && streams.iter().all(|stream| stream.health == StreamHealth::Running)
        };
        let mut running = Vec::new();
        while !is_healthy() && start.elapsed() < Duration::from_secs(10) {
            for stream in engine.status().streams {
                if stream.health == StreamHealth::Running && !running.contains(&stream.role) {
                    running.push(stream.role);
                    println!("  {:?} em {} ms", stream.role, start.elapsed().as_millis());
                }
            }
            sleep(Duration::from_millis(5));
        }
        self.check(&format!("{what} em {} ms", start.elapsed().as_millis()), is_healthy());
        if !is_healthy() {
            println!("  {:#?}", engine.status());
        }
        Ok(())
    }

    fn expect_node(&mut self, name: &str, should_exist: bool, when: &str) -> Outcome<()> {
        let exists = self.server.node_id(name)?.is_some();
        let text = if should_exist { "existe" } else { "não existe" };
        self.check(&format!("{name} {text} {when}"), exists == should_exist);
        Ok(())
    }

    fn check(&mut self, what: &str, is_right: bool) {
        println!("  [{}] {what}", if is_right { "ok" } else { "FALHOU" });
        self.failures += usize::from(!is_right);
    }

    fn wav(&self, name: &str) -> std::path::PathBuf {
        self.server.path(&format!("{name}.wav"))
    }
}

fn state() -> MixerState {
    let mut state = MixerState::default();
    state.devices.sink = Some("telstar.sink".into());
    state.devices.monitor = Some("headset".into());
    state.devices.stream = Some("telstar.live".into());
    state.devices.microphone = Some("microphone".into());
    state.devices.virtual_microphone = Some("telstar.microphone".into());
    state.devices.calls = Some("telstar.calls".into());
    // Um tom contínuo é ruído para o filtro.
    state.microphone.noise_suppression = false;
    for (program, channel) in [("game", "game"), ("browser", "media"), ("calls", "chat")] {
        state.routes.insert(program.into(), channel.into());
    }
    for (channel, monitor, stream) in
        [("game", 1.0, 0.5), ("media", 0.5, 1.0), ("chat", 0.8, 0.0), (MASTER, 0.9, 1.0)]
    {
        level(&mut state, channel, Mix::Monitor).set_volume(monitor);
        level(&mut state, channel, Mix::Stream).set_volume(stream);
    }
    state
}

fn level<'a>(state: &'a mut MixerState, channel: &str, mix: Mix) -> &'a mut Level {
    let levels = if channel == MASTER {
        &mut state.master
    } else {
        let mut channels = state.channels.iter_mut();
        &mut channels.find(|it| it.id == channel).expect("canal do estado padrão").levels
    };
    match mix {
        Mix::Monitor => &mut levels.monitor,
        Mix::Stream => &mut levels.stream,
    }
}

/// Segundos de processador gastos por este processo, que só tem o motor.
fn processor_time() -> Outcome<f64> {
    const TICKS_PER_SECOND: f64 = 100.0;
    let status = std::fs::read_to_string("/proc/self/stat")?;
    let fields = status.rsplit(')').next().unwrap_or_default().split_whitespace();
    let ticks: u64 = fields.skip(11).take(2).filter_map(|field| field.parse::<u64>().ok()).sum();
    Ok(ticks as f64 / TICKS_PER_SECOND)
}
