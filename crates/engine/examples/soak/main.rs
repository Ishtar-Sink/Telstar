//! Prova de resistência do motor em dispositivos reais, sem som audível.
//!
//! `soak <entrada> <saída> <segundos> [microfone]`, com trechos dos nomes dos dispositivos. A
//! entrada precisa ser um dispositivo virtual mudo: os tons de teste tocam nela em volume normal.
//! O surround só é medido com ela configurada em 7.1.
//! Na saída, o ganho é de cerca de -84 dBFS.
//!
//! O programa se abre várias vezes: um processo por tom, um para o motor e este, que captura o
//! motor e confere o resultado. Nenhuma amostra é gravada.

#[cfg(windows)]
mod analysis;
#[cfg(windows)]
mod engine_process;
#[cfg(windows)]
mod loopback;
#[cfg(windows)]
mod signal_process;
#[cfg(windows)]
mod soak;

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    windows_core::init_mta()?;
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match arguments.as_slice() {
        ["tone", device, frequency] => signal_process::play_tone(device, frequency.parse()?),
        ["rear-left", device, frequency] => {
            signal_process::play_rear_left(device, frequency.parse()?)
        }
        ["pulse", device] => signal_process::play_pulses(device),
        ["engine", sink, output, microphone @ ..] => {
            engine_process::run(sink, output, microphone.first().copied())
        }
        [sink, output, seconds, microphone @ ..] => {
            soak::run(sink, output, seconds.parse()?, microphone.first().copied())
        }
        _ => Err("uso: soak <entrada> <saída> <segundos> [microfone]".into()),
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Este teste usa dispositivos de som do Windows.");
}
