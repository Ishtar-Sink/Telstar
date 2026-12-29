//! Prova da entrada de chamadas e da pausa da redução de ruído, sem som audível.
//!
//! `calls tone <segundos> <saída>` toca um tom na categoria de chamada, que o Windows não entrega na
//! captura por programa. `calls engine <segundos> <modelo> <chamadas> <microfone> <saída>` roda o
//! motor com o geral mudo e mostra, a cada segundo, o que chega e quanto o processador trabalha.

#[cfg(windows)]
mod probe {
    use std::{
        collections::VecDeque,
        error::Error,
        f32::consts::TAU,
        time::{Duration, Instant},
    };

    use telstar_core::{
        AudioEngine, Command, DeviceDirection, DeviceRole, MixSelection, MixerState,
        SuppressionModel, CALLS, MASTER,
    };
    use telstar_engine::WasapiEngine;
    use wasapi::{
        AudioClientProperties, DeviceEnumerator, Direction, SampleType, StreamCategory, StreamMode,
        WaveFormat,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

    type Outcome = Result<(), Box<dyn Error>>;

    pub fn tone(length: Duration, name: &str) -> Outcome {
        windows_core::init_mta()?;
        let device = DeviceEnumerator::new()?
            .get_device_collection(Direction::Render)?
            .into_iter()
            .filter_map(Result::ok)
            .find(|it| it.get_friendlyname().is_ok_and(|found| found.contains(name)))
            .ok_or("saída não encontrada")?;
        let mut client = device.get_iaudioclient()?;
        let properties = AudioClientProperties::new().set_category(StreamCategory::Communications);
        client.set_properties(properties)?;
        let format = WaveFormat::new(32, 32, SampleType::Float, 48_000, 2, None);
        let mode = StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: 0 };
        client.initialize_client(&format, Direction::Render, mode, None)?;
        let ready = client.set_get_eventhandle()?;
        let writer = client.get_audiorenderclient()?;
        client.start_stream()?;
        let mut phase = 0.0f32;
        let end = Instant::now() + length;
        while Instant::now() < end {
            let _ = ready.wait_for_event(100);
            let frames = client.get_available_space_in_frames()? as usize;
            let mut bytes = VecDeque::with_capacity(frames * 8);
            for _ in 0..frames {
                phase = (phase + TAU * 440.0 / 48_000.0) % TAU;
                let sample = (phase.sin() * 0.01).to_le_bytes();
                bytes.extend(sample.iter().chain(&sample));
            }
            writer.write_to_device_from_deque(frames, &mut bytes, None)?;
        }
        Ok(())
    }

    pub fn engine(seconds: u64, model: &str, [calls, microphone, output]: [&str; 3]) -> Outcome {
        let engine = WasapiEngine::start()?;
        let devices = engine.devices()?;
        let mut state = MixerState::default();
        state.microphone.suppression_model = match model {
            "nvidia" => SuppressionModel::Nvidia,
            "advanced" => SuppressionModel::Advanced,
            _ => SuppressionModel::Light,
        };
        let (target, mix) = (MASTER.into(), MixSelection::Both);
        state.apply(Command::SetMuted { target, mix, muted: true })?;
        for (role, direction, name) in [
            (DeviceRole::Calls, DeviceDirection::Output, calls),
            (DeviceRole::Microphone, DeviceDirection::Input, microphone),
            (DeviceRole::Monitor, DeviceDirection::Output, output),
        ] {
            let found =
                devices.iter().find(|it| it.direction == direction && it.name.contains(name));
            let device = Some(found.ok_or("dispositivo não encontrado")?.id.clone());
            state.apply(Command::SetDevice { role, device })?;
        }
        engine.sync(&state);
        for second in 1..=seconds {
            let before = processor_time();
            std::thread::sleep(Duration::from_secs(1));
            let load = (processor_time() - before).as_secs_f32() * 100.0;
            let peak = engine.meters().applications.get(CALLS).copied().unwrap_or_default();
            let status = engine.status();
            let calls = status.streams.iter().find(|it| it.role == DeviceRole::Calls);
            println!(
                "{second:3} s: chamadas {peak:.4} {:?} | processador {load:.1}% | filtro {:?} | {:?}",
                calls.map(|it| (it.health, &it.detail)),
                status.nvidia_filter,
                engine.applications().iter().map(|it| (&it.executable, it.active)).collect::<Vec<_>>(),
            );
        }
        Ok(())
    }

    /// Tempo de processador gasto pelo processo até agora.
    fn processor_time() -> Duration {
        let mut times = [Default::default(); 4];
        let [created, exited, kernel, user] = &mut times;
        // SAFETY: os quatro destinos vivem durante a chamada, e o processo é o atual.
        unsafe { GetProcessTimes(GetCurrentProcess(), created, exited, kernel, user) };
        let ticks = [*kernel, *user]
            .map(|time| u64::from(time.dwHighDateTime) << 32 | u64::from(time.dwLowDateTime));
        Duration::from_nanos((ticks[0] + ticks[1]) * 100)
    }
}

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match arguments[..] {
        ["tone", seconds, output] => {
            probe::tone(std::time::Duration::from_secs(seconds.parse()?), output)
        }
        ["engine", seconds, model, calls, microphone, output] => {
            probe::engine(seconds.parse()?, model, [calls, microphone, output])
        }
        _ => Err("uso: calls tone|engine <segundos> ...".into()),
    }
}

#[cfg(not(windows))]
fn main() {
    println!("Este exemplo só funciona no Windows.");
}
