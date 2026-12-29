use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle};

use crate::{panel, window};

const OPEN: &str = "open";
const QUIT: &str = "quit";

pub fn create(app: &App) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, OPEN, "Abrir o Telstar", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit =
        MenuItem::with_id(app, QUIT, "Sair e restaurar a saída de áudio", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &separator, &quit])?;

    let mut tray = TrayIconBuilder::new()
        .tooltip("Telstar")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            OPEN => window::show_main(app),
            QUIT => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| answer(tray.app_handle(), event));
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// Um clique abre ou fecha o painel de volumes; dois abrem o mixer.
fn answer(app: &AppHandle, event: TrayIconEvent) {
    match event {
        TrayIconEvent::Click { button: MouseButton::Left, button_state, position, .. } => {
            match button_state {
                MouseButtonState::Down => panel::press(app),
                MouseButtonState::Up => panel::release(app, position),
            }
        }
        TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } => {
            panel::hide(app);
            window::show_main(app);
        }
        _ => {}
    }
}
