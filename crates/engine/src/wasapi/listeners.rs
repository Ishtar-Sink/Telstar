//! Descobre se algum programa está ouvindo o microfone tratado.

use std::time::{Duration, Instant};

use telstar_core::{DeviceId, Devices};

use super::{devices, sessions::SessionWatcher};

/// Listar os dispositivos custa mais que olhar as sessões deles, e eles quase nunca mudam.
const LISTING_INTERVAL: Duration = Duration::from_secs(5);

/// Olha todas as entradas de som menos o microfone físico, porque o Windows não diz qual delas é a
/// outra ponta de um cabo. Errar para mais só custa processador; para menos, a limpeza da voz.
#[derive(Default)]
pub struct Listeners {
    recording_ends: Vec<(DeviceId, SessionWatcher)>,
    playing_ends: [SessionWatcher; 2],
    listed_at: Option<Instant>,
}

impl Listeners {
    pub fn is_anyone_listening(&mut self, devices: &Devices, now: Instant) -> bool {
        if self.listed_at.is_none_or(|at| now.duration_since(at) >= LISTING_INTERVAL) {
            let Ok(ids) = devices::recording_ids() else { return true };
            self.recording_ends.retain(|(id, _)| ids.contains(id));
            for id in ids {
                if !self.recording_ends.iter().any(|(known, _)| *known == id) {
                    self.recording_ends.push((id, SessionWatcher::default()));
                }
            }
            self.listed_at = Some(now);
        }
        // O OBS também sabe gravar direto da ponta em que o Telstar toca.
        let playing_ids = [&devices.stream, &devices.virtual_microphone];
        let playing = playing_ids.into_iter().zip(&mut self.playing_ends);
        let playing = playing.filter_map(|(id, watcher)| Some((id.as_ref()?, watcher)));
        let recording = self.recording_ends.iter_mut().map(|(id, watcher)| (&*id, watcher));
        recording
            .filter(|(id, _)| devices.microphone.as_ref() != Some(*id))
            .chain(playing)
            // Um dispositivo que saiu não tem ouvintes.
            .any(|(id, watcher)| watcher.is_used_by_others(id).unwrap_or(false))
    }
}
