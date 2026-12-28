//! Mede o que chega à ponta de saída de um cabo virtual, sem tocar nem gravar nada.
//!
//! `cable_level <segundos> <entrada>...`, com trechos dos nomes. Mostra, para cada entrada, o pico
//! e quanto dele é o tom de 440 Hz do `soak tone`.

#[cfg(windows)]
mod probe {
    use std::{
        error::Error,
        f32::consts::TAU,
        time::{Duration, Instant},
    };

    use wasapi::{DeviceEnumerator, Direction, SampleType, StreamMode, WaveFormat};

    const RATE: usize = 48_000;
    const TONE: f32 = 440.0;

    pub fn measure(name: &str, length: Duration) -> Result<String, Box<dyn Error>> {
        windows_core::init_mta()?;
        let device = DeviceEnumerator::new()?
            .get_device_collection(Direction::Capture)?
            .into_iter()
            .filter_map(Result::ok)
            .find(|it| it.get_friendlyname().is_ok_and(|found| found.contains(name)))
            .ok_or("entrada não encontrada")?;
        let mut client = device.get_iaudioclient()?;
        let format = WaveFormat::new(32, 32, SampleType::Float, RATE, 2, None);
        let mode = StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: 0 };
        client.initialize_client(&format, Direction::Capture, mode, None)?;
        let ready = client.set_get_eventhandle()?;
        let reader = client.get_audiocaptureclient()?;
        client.start_stream()?;

        let mut bytes = vec![0; RATE * 8];
        let mut samples = Vec::new();
        let end = Instant::now() + length;
        while Instant::now() < end {
            let _ = ready.wait_for_event(100);
            while reader.get_next_packet_size()?.unwrap_or(0) > 0 {
                let (count, _) = reader.read_from_device(&mut bytes)?;
                let frames = bytes[..count as usize * 8].as_chunks::<8>().0;
                samples.extend(
                    frames.iter().map(|it| f32::from_le_bytes([it[0], it[1], it[2], it[3]])),
                );
            }
        }
        let peak = samples.iter().fold(0f32, |peak, sample| peak.max(sample.abs()));
        let tone = tone_amplitude(&samples);
        Ok(format!("pico {peak:.4}, tom {tone:.4}, {} quadros", samples.len()))
    }

    /// Média das janelas de 0,1 s, que têm um número inteiro de ciclos do tom.
    fn tone_amplitude(samples: &[f32]) -> f32 {
        let windows = samples.as_chunks::<{ RATE / 10 }>().0.iter();
        let count = windows.len().max(1) as f32;
        let total: f32 = windows
            .map(|window| {
                let (sine, cosine) =
                    window.iter().enumerate().fold((0.0, 0.0), |sum, (index, it)| {
                        let angle = TAU * TONE * index as f32 / RATE as f32;
                        (sum.0 + it * angle.sin(), sum.1 + it * angle.cos())
                    });
                2.0 * f32::hypot(sine, cosine) / window.len() as f32
            })
            .sum();
        total / count
    }
}

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = std::env::args().skip(1);
    let seconds = arguments.next().ok_or("uso: cable_level <segundos> <entrada>...")?.parse()?;
    let length = std::time::Duration::from_secs(seconds);
    let probes: Vec<_> = arguments
        .map(|name| {
            std::thread::spawn(move || {
                let level = probe::measure(&name, length).unwrap_or_else(|error| error.to_string());
                format!("{name}: {level}")
            })
        })
        .collect();
    for probe in probes {
        println!("{}", probe.join().map_err(|_| "a medição falhou")?);
    }
    Ok(())
}

#[cfg(not(windows))]
fn main() {
    println!("Este exemplo só funciona no Windows.");
}
