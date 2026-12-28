use std::{error::Error, f64::consts::TAU, io::Read};

use windows_sys::{w, Win32::System::Threading::AvSetMmThreadCharacteristicsW};

use wasapi::{DeviceEnumerator, Direction, SampleType, StreamMode, WaveFormat};

pub const AMPLITUDE: f64 = 0.5;
pub const PULSE_PERIOD: u64 = 24_000;
const PULSE_LENGTH: u64 = 4_800;

pub fn stream_format() -> (WaveFormat, StreamMode) {
    let format = WaveFormat::new(32, 32, SampleType::Float, 48_000, 2, None);
    (format, StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: 0 })
}

pub fn play_tone(device: &str, frequency: f64) -> Result<(), Box<dyn Error>> {
    play(device, |index| AMPLITUDE * (TAU * frequency * index as f64 / 48_000.0).sin())
}

pub fn play_pulses(device: &str) -> Result<(), Box<dyn Error>> {
    play(device, |index| {
        if index % PULSE_PERIOD < PULSE_LENGTH {
            AMPLITUDE * (TAU * 1_000.0 * index as f64 / 48_000.0).sin()
        } else {
            0.0
        }
    })
}

/// Sem isto, a carga da máquina interrompe o próprio tom e parece falha do motor.
pub fn raise_priority() {
    let mut task_index = 0;
    // SAFETY: o nome é um literal terminado em zero e o destino vive durante a chamada. O processo
    // só tem este papel, então a prioridade vale até ele acabar.
    unsafe { AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut task_index) };
}

/// Encerra quando quem abriu este processo morre: um tom órfão estragaria o próximo teste.
fn exit_with_parent() {
    std::thread::spawn(|| {
        let _ = std::io::stdin().read_to_end(&mut Vec::new());
        std::process::exit(0);
    });
}

/// Toca até ser encerrado por quem o abriu.
fn play(device: &str, signal: impl Fn(u64) -> f64) -> Result<(), Box<dyn Error>> {
    let collection = DeviceEnumerator::new()?.get_device_collection(Direction::Render)?;
    let device = collection
        .into_iter()
        .filter_map(Result::ok)
        .find(|it| it.get_friendlyname().is_ok_and(|name| name.contains(device)))
        .ok_or("entrada não encontrada")?;
    exit_with_parent();
    raise_priority();
    let mut client = device.get_iaudioclient()?;
    let (format, mode) = stream_format();
    client.initialize_client(&format, Direction::Render, mode, None)?;
    let ready = client.set_get_eventhandle()?;
    let renderer = client.get_audiorenderclient()?;
    client.start_stream()?;
    let mut position = 0;
    loop {
        let count = u64::from(client.get_available_space_in_frames()?);
        let block: Vec<u8> = (position..position + count)
            .flat_map(|index| [signal(index) as f32; 2])
            .flat_map(f32::to_le_bytes)
            .collect();
        renderer.write_to_device(&block, None)?;
        position += count;
        ready.wait_for_event(2_000)?;
    }
}
