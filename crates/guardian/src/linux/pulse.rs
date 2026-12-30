//! Saídas e volumes pelo `pactl`, que fala com o PipeWire e devolve tudo em JSON.

use std::collections::HashMap;
use std::process::Command;

use serde::Deserialize;
use telstar_core::DeviceId;

use crate::ports::{AudioEndpoints, Output, OutputKind, PortError, PortResult, Role, Volume};

/// O mesmo nome que o motor dá à entrada dos programas.
const PROGRAM_SINK: &str = "telstar.sink";
/// 100% na escala do servidor, que é cúbica.
const FULL: f32 = 65_536.0;
const SILENCE_DB: f32 = -100.0;
const STEP_DB: f32 = 0.1;

pub struct Pulse;

#[derive(Deserialize)]
struct Sink {
    name: String,
    #[serde(default)]
    flags: Vec<String>,
    /// Nomes dos canais, separados por vírgula, na ordem em que o volume deles é escrito.
    channel_map: String,
    volume: HashMap<String, ChannelVolume>,
    #[serde(default)]
    properties: HashMap<String, String>,
}

#[derive(Deserialize)]
struct ChannelVolume {
    value: u32,
}

impl Sink {
    fn kind(&self) -> OutputKind {
        let is_hardware = self.flags.iter().any(|flag| flag == "HARDWARE");
        if !is_hardware {
            OutputKind::Virtual
        } else if self.name.contains("hdmi") {
            OutputKind::Display
        } else {
            OutputKind::Speakers
        }
    }

    fn channel_volumes(&self) -> Vec<u32> {
        let channels = self.channel_map.split(',');
        channels.filter_map(|channel| Some(self.volume.get(channel.trim())?.value)).collect()
    }

    fn decibels(&self) -> f32 {
        let loudest = self.channel_volumes().into_iter().max().unwrap_or(0);
        if loudest == 0 {
            return SILENCE_DB;
        }
        (60.0 * (loudest as f32 / FULL).log10()).max(SILENCE_DB)
    }

    /// O volume de cada canal para o mais alto ficar em `decibels`, sem mudar o equilíbrio.
    fn volumes_at(&self, decibels: f32) -> Vec<u32> {
        let volumes = self.channel_volumes();
        let loudest = volumes.iter().copied().max().unwrap_or(0) as f32;
        let goal = FULL * 10_f32.powf(decibels / 60.0);
        let scale =
            |volume: u32| if loudest == 0.0 { goal } else { volume as f32 * goal / loudest };
        volumes.into_iter().map(|volume| scale(volume).round() as u32).collect()
    }
}

impl AudioEndpoints for Pulse {
    fn active_outputs(&self) -> PortResult<Vec<Output>> {
        Ok(sinks()?.into_iter().map(|sink| Output { kind: sink.kind(), id: sink.name }).collect())
    }

    fn default_output(&self, _: Role) -> PortResult<Option<DeviceId>> {
        let name = pactl(&["get-default-sink"])?;
        // Sem nenhuma saída, o servidor devolve o próprio apelido.
        Ok(Some(name.trim().to_owned()).filter(|name| !name.is_empty() && !name.starts_with('@')))
    }

    fn set_default_output(&mut self, id: &DeviceId, _: Role) -> PortResult<()> {
        pactl(&["set-default-sink", id]).map(drop)
    }

    fn volume(&self, id: &DeviceId) -> PortResult<Volume> {
        let current = find(id)?.decibels();
        // O sistema deixa passar de 100%, e quem já passou não pode ser obrigado a baixar.
        Ok(Volume { current, min: SILENCE_DB, max: current.max(0.0), step: STEP_DB })
    }

    fn set_volume(&mut self, id: &DeviceId, decibels: f32) -> PortResult<()> {
        let volumes: Vec<_> =
            find(id)?.volumes_at(decibels).iter().map(ToString::to_string).collect();
        let mut arguments = vec!["set-sink-volume", id];
        arguments.extend(volumes.iter().map(String::as_str));
        pactl(&arguments).map(drop)
    }
}

/// Os programas que ainda estiverem nela passam para a saída padrão.
pub fn remove_program_sink() -> PortResult<()> {
    let Ok(sink) = find(PROGRAM_SINK) else { return Ok(()) };
    let id = sink
        .properties
        .get("object.id")
        .ok_or_else(|| PortError("a entrada virtual não informou o número dela".into()))?;
    run("pw-cli", &["destroy", id]).map(drop)
}

fn sinks() -> PortResult<Vec<Sink>> {
    let list = pactl(&["--format=json", "list", "sinks"])?;
    serde_json::from_str(&list).map_err(|error| PortError(format!("resposta do pactl: {error}")))
}

fn find(id: &str) -> PortResult<Sink> {
    sinks()?
        .into_iter()
        .find(|sink| sink.name == id)
        .ok_or_else(|| PortError(format!("a saída {id} não está ativa")))
}

fn pactl(arguments: &[&str]) -> PortResult<String> {
    run("pactl", arguments)
}

fn run(program: &str, arguments: &[&str]) -> PortResult<String> {
    let output = Command::new(program)
        // Em alguns idiomas o número decimal sairia com vírgula, que o JSON não aceita.
        .env("LC_ALL", "C")
        .args(arguments)
        .output()
        .map_err(|error| PortError(format!("{program}: {error}")))?;
    if !output.status.success() {
        let reason = String::from_utf8_lossy(&output.stderr);
        return Err(PortError(format!("{program} {}: {}", arguments[0], reason.trim())));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sink(left: u32, right: u32) -> Sink {
        serde_json::from_value(serde_json::json!({
            "name": "alsa_output.usb",
            "flags": ["HARDWARE"],
            "channel_map": "front-left,front-right",
            "volume": { "front-right": { "value": right }, "front-left": { "value": left } },
        }))
        .unwrap()
    }

    #[test]
    fn the_scale_is_cubic() {
        assert_eq!(sink(65_536, 65_536).decibels(), 0.0);
        assert!((sink(32_768, 32_768).decibels() + 18.06).abs() < 0.01);
        assert_eq!(sink(0, 0).decibels(), SILENCE_DB);
    }

    #[test]
    fn a_new_volume_keeps_the_balance() {
        assert_eq!(sink(65_536, 32_768).volumes_at(-18.0618), [32_768, 16_384]);
        assert_eq!(sink(0, 0).volumes_at(0.0), [65_536, 65_536]);
    }
}
