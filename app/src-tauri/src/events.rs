use std::sync::Arc;
use std::thread;

use tauri::{AppHandle, Emitter};
use telstar_service::{MixerService, ServiceEvent};

use crate::{autostart, overlay};

const STATE: &str = "mixer://state";
const LEVEL_FEEDBACK: &str = "mixer://level-feedback";

/// Leva os eventos do serviço para as janelas, a sobreposição e o início com o sistema.
pub fn forward(app: AppHandle, service: Arc<MixerService>) {
    let events = service.subscribe();
    let state = service.state();
    let mut starts_with_windows = state.behavior.start_with_windows;
    autostart::apply(&app, starts_with_windows);
    overlay::update_microphone(&app, &state);

    thread::spawn(move || {
        for event in events {
            let emitted = match event {
                ServiceEvent::StateChanged(state) => {
                    if state.behavior.start_with_windows != starts_with_windows {
                        starts_with_windows = state.behavior.start_with_windows;
                        autostart::apply(&app, starts_with_windows);
                    }
                    overlay::update_microphone(&app, &state);
                    app.emit(STATE, &*state)
                }
                ServiceEvent::LevelFeedback(feedback) => {
                    let sent = app.emit(LEVEL_FEEDBACK, &feedback);
                    overlay::show_volume(&app, &service.state());
                    sent
                }
            };
            if let Err(error) = emitted {
                tracing::warn!(%error, "evento não entregue às janelas");
            }
        }
    });
}
