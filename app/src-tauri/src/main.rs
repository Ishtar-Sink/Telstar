#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod commands;
mod events;
mod guardian;
#[cfg(target_os = "linux")]
mod layer_shell;
mod logging;
mod overlay;
mod panel;
mod tray;
#[cfg(target_os = "linux")]
mod webkit;
mod window;

use std::process::ExitCode;
use std::sync::Arc;

use tauri::{App, AppHandle, Manager, RunEvent};
use telstar_core::AudioEngine;
use telstar_service::api::{self, ApiServer};
use telstar_service::{MixerService, StateStore};

/// O instalador pede assim que o app aberto saia devolvendo o som às caixas.
const QUIT_ARGUMENT: &str = "--quit";

type SetupResult<T> = Result<T, Box<dyn std::error::Error>>;

fn main() -> ExitCode {
    if !asks_to_quit(std::env::args()) && guardian::hand_over() {
        return ExitCode::SUCCESS;
    }
    #[cfg(target_os = "linux")]
    webkit::avoid_blank_windows();
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, arguments, _| answer(app, arguments)))
        .invoke_handler(commands::handler())
        .on_window_event(window::handle_event)
        .setup(|app| setup(app))
        .build(tauri::generate_context!());

    match app {
        Ok(app) => {
            app.run(|app, event| {
                if let RunEvent::Exit = event {
                    app.state::<Arc<MixerService>>().flush();
                }
            });
            ExitCode::SUCCESS
        }
        Err(error) => {
            // Código diferente de zero: o vigia devolve o som às caixas e tenta de novo.
            tracing::error!(%error, "o app não abriu");
            ExitCode::FAILURE
        }
    }
}

fn asks_to_quit(arguments: impl IntoIterator<Item = String>) -> bool {
    arguments.into_iter().any(|argument| argument == QUIT_ARGUMENT)
}

/// O app foi aberto de novo com este já em execução.
fn answer(app: &AppHandle, arguments: Vec<String>) {
    if asks_to_quit(arguments) {
        app.exit(0);
    } else {
        window::show_main(app);
    }
}

fn setup(app: &mut App) -> SetupResult<()> {
    if asks_to_quit(std::env::args()) {
        // Chegou até aqui porque não havia outro aberto: nada a encerrar.
        std::process::exit(0);
    }

    app.manage(logging::start(&app.path().app_local_data_dir()?.join("logs"))?);

    let store = StateStore::new(app.path().app_config_dir()?.join("state.json"));
    let service = MixerService::new(start_engine()?, store);
    let server: ApiServer = api::serve(service.clone(), api::default_address())?;
    app.manage(server);
    app.manage(service.clone());

    panel::create_window(app)?;
    tray::create(app)?;
    overlay::create_windows(app)?;
    events::forward(app.handle().clone(), service);

    if std::env::args().any(|argument| argument == "--hidden") {
        window::hide_main(app.handle());
    } else {
        window::show_main(app.handle());
    }
    Ok(())
}

#[cfg(windows)]
fn start_engine() -> SetupResult<Arc<dyn AudioEngine>> {
    Ok(Arc::new(telstar_engine::WasapiEngine::start()?))
}

#[cfg(target_os = "linux")]
fn start_engine() -> SetupResult<Arc<dyn AudioEngine>> {
    Ok(Arc::new(telstar_engine::PipewireEngine::start()?))
}
