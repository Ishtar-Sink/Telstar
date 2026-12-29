use std::sync::Arc;

use tauri::ipc::{Invoke, Response};
use tauri::{AppHandle, State};
use telstar_core::{
    built_in_presets, AudioApplication, AudioDevice, Command, EngineStatus, EqualizerPreset,
    Meters, MicrophoneTestAction, MicrophoneTestStatus, MixerState,
};
use telstar_service::{CommandOrigin, MixerService};

use crate::{overlay, panel, window};

type Service<'a> = State<'a, Arc<MixerService>>;

pub fn handler() -> impl Fn(Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        get_state,
        get_devices,
        get_applications,
        get_application_icon,
        get_status,
        get_meters,
        get_equalizer_presets,
        get_microphone_test,
        control_microphone_test,
        execute,
        hide_volume_overlay,
        resize_panel,
        hide_panel,
        open_mixer
    ]
}

#[tauri::command]
fn get_state(service: Service) -> MixerState {
    service.state()
}

// Enumerar dispositivos pode demorar; fora da linha principal, a janela não trava.
#[tauri::command(async)]
fn get_devices(service: Service) -> Result<Vec<AudioDevice>, String> {
    service.engine().devices().map_err(|error| error.to_string())
}

#[tauri::command]
fn get_applications(service: Service) -> Vec<AudioApplication> {
    service.engine().applications()
}

/// PNG do ícone, vazio quando o programa não tem um. Fora da linha principal: lê o executável.
#[tauri::command(async)]
fn get_application_icon(service: Service, executable: String) -> Response {
    Response::new(service.engine().application_icon(&executable).unwrap_or_default())
}

#[tauri::command]
fn get_status(service: Service) -> EngineStatus {
    service.engine().status()
}

#[tauri::command]
fn get_meters(service: Service) -> Meters {
    service.engine().meters()
}

#[tauri::command]
fn get_equalizer_presets() -> Vec<EqualizerPreset> {
    built_in_presets()
}

#[tauri::command]
fn get_microphone_test(service: Service) -> MicrophoneTestStatus {
    service.engine().microphone_test()
}

#[tauri::command]
fn control_microphone_test(service: Service, action: MicrophoneTestAction) -> Result<(), String> {
    service.engine().control_microphone_test(action).map_err(|error| error.to_string())
}

#[tauri::command]
fn execute(service: Service, command: Command) -> Result<MixerState, String> {
    service.execute(command, CommandOrigin::Interface).map_err(|error| error.to_string())
}

#[tauri::command]
fn hide_volume_overlay(app: AppHandle) {
    overlay::hide_volume(&app);
}

#[tauri::command]
fn resize_panel(app: AppHandle, height: f64) {
    panel::resize(&app, height);
}

#[tauri::command]
fn hide_panel(app: AppHandle) {
    panel::hide(&app);
}

#[tauri::command]
fn open_mixer(app: AppHandle) {
    panel::hide(&app);
    window::show_main(&app);
}
