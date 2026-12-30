use tauri::{
    App, AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use telstar_core::{MixerState, OverlayPosition};

#[cfg(target_os = "linux")]
use crate::layer_shell::{self, Margins};

const VOLUME: &str = "overlay-volume";
const MICROPHONE: &str = "overlay-microphone";
const VOLUME_SIZE: LogicalSize<f64> = LogicalSize::new(260.0, 64.0);
const MICROPHONE_SIZE: LogicalSize<f64> = LogicalSize::new(44.0, 44.0);
const MARGIN: f64 = 24.0;
const GAP: f64 = 8.0;

/// As janelas nascem escondidas para que a primeira mudança de volume apareça sem atraso.
pub fn create_windows(app: &App) -> tauri::Result<()> {
    create_window(app, VOLUME, VOLUME_SIZE)?;
    create_window(app, MICROPHONE, MICROPHONE_SIZE)
}

pub fn show_volume(app: &AppHandle, state: &MixerState) {
    if !state.overlay.volume_enabled {
        return;
    }
    let position = state.overlay.volume_position;
    let shares_corner = is_microphone_shown(state) && state.overlay.microphone_position == position;
    let offset = if shares_corner { MICROPHONE_SIZE.height + GAP } else { 0.0 };
    show(app, VOLUME, VOLUME_SIZE, position, offset);
}

pub fn hide_volume(app: &AppHandle) {
    hide(app, VOLUME);
}

pub fn update_microphone(app: &AppHandle, state: &MixerState) {
    if is_microphone_shown(state) {
        show(app, MICROPHONE, MICROPHONE_SIZE, state.overlay.microphone_position, 0.0);
    } else {
        hide(app, MICROPHONE);
    }
}

fn is_microphone_shown(state: &MixerState) -> bool {
    let is_muted = state.microphone_channel().is_some_and(|channel| channel.levels.stream.muted);
    state.overlay.microphone_enabled && is_muted
}

fn create_window(app: &App, label: &str, size: LogicalSize<f64>) -> tauri::Result<()> {
    let builder = WebviewWindowBuilder::new(app, label, WebviewUrl::default())
        .title("Telstar")
        .inner_size(size.width, size.height)
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focusable(false)
        .focused(false)
        .visible(false);
    #[cfg(target_os = "linux")]
    let builder = builder.resizable(layer_shell::is_supported());
    let window = builder.build()?;
    #[cfg(target_os = "linux")]
    layer_shell::attach(&window, layer_shell::Keyboard::Never)?;
    ignore_pointer(&window)
}

#[cfg(not(target_os = "linux"))]
fn ignore_pointer(window: &WebviewWindow) -> tauri::Result<()> {
    window.set_ignore_cursor_events(true)
}

/// Pelo GTK, que guarda a região até a janela aparecer. A `tao` exige uma superfície já criada, e
/// a de uma janela presa à borda só nasce na primeira exibição.
#[cfg(target_os = "linux")]
fn ignore_pointer(window: &WebviewWindow) -> tauri::Result<()> {
    use gtk::{cairo::Region, prelude::WidgetExt};

    window.gtk_window()?.input_shape_combine_region(Some(&Region::create()));
    Ok(())
}

fn show(
    app: &AppHandle,
    label: &str,
    size: LogicalSize<f64>,
    position: OverlayPosition,
    offset: f64,
) {
    let Some(window) = app.get_webview_window(label) else { return };
    let shown = place(&window, size, position, offset)
        .and_then(|()| window.show())
        // Outra janela pode ter tomado o topo desde a última vez.
        .and_then(|()| window.set_always_on_top(true));
    if let Err(error) = shown {
        tracing::warn!(%error, label, "a sobreposição não apareceu");
    }
}

fn hide(app: &AppHandle, label: &str) {
    if let Some(window) = app.get_webview_window(label) {
        let _ = window.hide();
    }
}

fn place(
    window: &WebviewWindow,
    size: LogicalSize<f64>,
    position: OverlayPosition,
    offset: f64,
) -> tauri::Result<()> {
    #[cfg(target_os = "linux")]
    if layer_shell::is_supported() {
        return layer_shell::place(window, margins(position, offset));
    }
    let Some(monitor) = window.primary_monitor()? else { return Ok(()) };
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let origin = area.position.to_logical::<f64>(scale);
    let area = area.size.to_logical::<f64>(scale);
    let corner = corner(position, area, size, offset);
    window.set_position(LogicalPosition::new(origin.x + corner.x, origin.y + corner.y))
}

/// A mesma posição de [`corner`], em distância das bordas. Sem as laterais, fica no centro.
#[cfg(target_os = "linux")]
fn margins(position: OverlayPosition, offset: f64) -> Margins {
    use OverlayPosition::*;
    let side = MARGIN as i32;
    let edge = side + offset as i32;
    Margins {
        top: matches!(position, TopLeft | TopCenter | TopRight).then_some(edge),
        bottom: matches!(position, BottomLeft | BottomCenter | BottomRight).then_some(edge),
        left: matches!(position, TopLeft | BottomLeft).then_some(side),
        right: matches!(position, TopRight | BottomRight).then_some(side),
    }
}

/// Canto superior esquerdo da janela dentro da área útil; `offset` afasta da borda horizontal.
fn corner(
    position: OverlayPosition,
    area: LogicalSize<f64>,
    size: LogicalSize<f64>,
    offset: f64,
) -> LogicalPosition<f64> {
    use OverlayPosition::*;
    let x = match position {
        TopLeft | BottomLeft => MARGIN,
        TopCenter | BottomCenter => (area.width - size.width) / 2.0,
        TopRight | BottomRight => area.width - size.width - MARGIN,
    };
    let y = match position {
        TopLeft | TopCenter | TopRight => MARGIN + offset,
        BottomLeft | BottomCenter | BottomRight => area.height - size.height - MARGIN - offset,
    };
    LogicalPosition::new(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: LogicalSize<f64> = LogicalSize::new(1920.0, 1040.0);

    #[test]
    fn stacks_away_from_the_edge_it_is_attached_to() {
        let top = corner(OverlayPosition::TopRight, AREA, VOLUME_SIZE, 52.0);
        assert_eq!((top.x, top.y), (1636.0, 76.0));

        let bottom = corner(OverlayPosition::BottomLeft, AREA, VOLUME_SIZE, 52.0);
        assert_eq!((bottom.x, bottom.y), (24.0, 900.0));
    }
}
