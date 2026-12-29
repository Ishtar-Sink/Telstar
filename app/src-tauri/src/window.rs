use tauri::{AppHandle, Manager, Webview, WebviewWindow, Window, WindowEvent};

use crate::panel;

pub const MAIN: &str = "main";

/// Mostra a página junto com a janela.
pub fn show(window: &WebviewWindow) -> tauri::Result<()> {
    page(window).show()?;
    window.show()
}

/// Esconder só a janela não avisa a página, que continuaria a desenhar e a consultar o motor.
pub fn hide(window: &WebviewWindow) -> tauri::Result<()> {
    window.hide()?;
    page(window).hide()
}

fn page(window: &WebviewWindow) -> &Webview {
    window.as_ref()
}

pub fn hide_main(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN) else { return };
    if let Err(error) = hide(&window) {
        tracing::warn!(%error, "a janela principal não se escondeu");
    }
}

pub fn show_main(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN) else { return };
    let shown = show(&window).and_then(|()| window.unminimize()).and_then(|()| window.set_focus());
    if let Err(error) = shown {
        tracing::warn!(%error, "a janela principal não apareceu");
    }
}

pub fn handle_event(window: &Window, event: &WindowEvent) {
    match (window.label(), event) {
        // Fechar só esconde: o som continua, e a saída fica no menu da bandeja.
        (MAIN, WindowEvent::CloseRequested { api, .. }) => {
            api.prevent_close();
            hide_main(window.app_handle());
        }
        (panel::LABEL, WindowEvent::CloseRequested { api, .. }) => {
            api.prevent_close();
            panel::hide(window.app_handle());
        }
        // Um clique em qualquer outro lugar fecha o painel.
        (panel::LABEL, WindowEvent::Focused(false)) => panel::hide(window.app_handle()),
        _ => {}
    }
}
