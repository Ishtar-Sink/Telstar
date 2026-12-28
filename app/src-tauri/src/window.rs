use tauri::{AppHandle, Manager, Window, WindowEvent};

pub const MAIN: &str = "main";

pub fn show_main(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN) else { return };
    let shown = window.show().and_then(|()| window.unminimize()).and_then(|()| window.set_focus());
    if let Err(error) = shown {
        tracing::warn!(%error, "a janela principal não apareceu");
    }
}

/// Fechar a janela só a esconde: o som continua, e a saída fica no menu da bandeja.
pub fn hide_instead_of_closing(window: &Window, event: &WindowEvent) {
    if let (MAIN, WindowEvent::CloseRequested { api, .. }) = (window.label(), event) {
        api.prevent_close();
        let _ = window.hide();
    }
}
