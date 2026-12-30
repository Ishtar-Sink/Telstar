//! Janelas presas às bordas da tela no Wayland, onde um programa não escolhe a posição das suas.
//!
//! O protocolo existe no COSMIC, no KDE e nos compositores wlroots. No X11 e no GNOME, vale o
//! posicionamento comum.

use gtk::{
    ffi::GtkWindow,
    glib::translate::ToGlibPtr,
    prelude::{GtkWindowExt, WidgetExt},
    ApplicationWindow,
};
use tauri::{LogicalSize, WebviewWindow};

/// Acima das janelas, inclusive as de tela cheia.
const OVERLAY_LAYER: i32 = 3;

#[derive(Clone, Copy)]
pub enum Keyboard {
    Never = 0,
    OnDemand = 2,
}

/// Distância de cada borda. `None` solta a janela dela; solta de duas opostas, fica no centro.
#[derive(Clone, Copy, Default)]
pub struct Margins {
    pub top: Option<i32>,
    pub bottom: Option<i32>,
    pub left: Option<i32>,
    pub right: Option<i32>,
}

/// Só depois de o GTK iniciar.
pub fn is_supported() -> bool {
    // SAFETY: não recebe nada; consulta o compositor já conectado.
    unsafe { ffi::gtk_layer_is_supported() != 0 }
}

/// Antes da primeira exibição, na linha principal.
///
/// A janela precisa nascer com `resizable(is_supported())`: com tamanho fixo, o GTK impõe um mínimo.
pub fn attach(window: &WebviewWindow, keyboard: Keyboard) -> tauri::Result<()> {
    if !is_supported() {
        return Ok(());
    }
    let window = window.gtk_window()?;
    // Sem um tamanho pedido, o GTK espera o compositor mudar o da janela para desenhar. Como ele não
    // muda, a primeira exibição ficaria vazia.
    let (width, height) = window.default_size();
    window.set_size_request(width, height);
    let window = pointer(&window);
    // SAFETY: `window` é uma janela viva, ainda sem superfície no compositor.
    unsafe {
        ffi::gtk_layer_init_for_window(window);
        ffi::gtk_layer_set_namespace(window, c"telstar".as_ptr());
        ffi::gtk_layer_set_layer(window, OVERLAY_LAYER);
        ffi::gtk_layer_set_keyboard_mode(window, keyboard as i32);
    }
    Ok(())
}

pub fn place(window: &WebviewWindow, margins: Margins) -> tauri::Result<()> {
    let target = window.clone();
    window.run_on_main_thread(move || {
        let Ok(window) = target.gtk_window() else { return };
        let window = pointer(&window);
        let Margins { top, bottom, left, right } = margins;
        // Na ordem de `GtkLayerShellEdge`.
        for (edge, margin) in (0..).zip([left, right, top, bottom]) {
            // SAFETY: `window` é uma janela viva, e esta é a linha do GTK.
            unsafe {
                ffi::gtk_layer_set_anchor(window, edge, i32::from(margin.is_some()));
                ffi::gtk_layer_set_margin(window, edge, margin.unwrap_or(0));
            }
        }
    })
}

/// O tamanho pedido é o menor que a janela aceita, e o compositor sempre dá o menor.
pub fn resize(window: &WebviewWindow, size: LogicalSize<f64>) -> tauri::Result<()> {
    let target = window.clone();
    window.run_on_main_thread(move || {
        let Ok(window) = target.gtk_window() else { return };
        window.set_size_request(size.width.ceil() as i32, size.height.ceil() as i32);
        window.resize(1, 1);
    })
}

fn pointer(window: &ApplicationWindow) -> *mut GtkWindow {
    let window: *mut gtk::ffi::GtkApplicationWindow = window.to_glib_none().0;
    window.cast()
}

/// O binding pronto parou numa versão anterior do GTK do Tauri.
mod ffi {
    use std::ffi::{c_char, c_int};

    use gtk::ffi::GtkWindow;

    extern "C" {
        pub fn gtk_layer_is_supported() -> c_int;
        pub fn gtk_layer_init_for_window(window: *mut GtkWindow);
        pub fn gtk_layer_set_namespace(window: *mut GtkWindow, name: *const c_char);
        pub fn gtk_layer_set_layer(window: *mut GtkWindow, layer: c_int);
        pub fn gtk_layer_set_keyboard_mode(window: *mut GtkWindow, mode: c_int);
        pub fn gtk_layer_set_anchor(window: *mut GtkWindow, edge: c_int, anchored: c_int);
        pub fn gtk_layer_set_margin(window: *mut GtkWindow, edge: c_int, margin: c_int);
    }
}
