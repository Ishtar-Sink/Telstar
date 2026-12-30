//! Painel que o ícone da bandeja abre: os volumes à mão, sem abrir o mixer.

use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use tauri::{
    App, AppHandle, Manager, PhysicalPosition, PhysicalRect, PhysicalSize, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder,
};

#[cfg(target_os = "linux")]
use crate::layer_shell::{self, Margins};
use crate::window;

pub const LABEL: &str = "panel";
const WIDTH: f64 = 372.0;
const INITIAL_HEIGHT: f64 = 320.0;
const MARGIN: f64 = 12.0;
/// Apertar o ícone já fecha o painel, que perdeu o foco. Neste prazo, o clique só o fechou.
const CLOSED_BY_CLICK: Duration = Duration::from_millis(300);

/// Nunca fica preso durante uma chamada de janela: ela pode voltar para cá pelo evento de foco.
pub struct Panel(Mutex<State>);

struct State {
    /// Onde o ícone foi clicado: diz em que monitor e de que lado da tela abrir.
    anchor: PhysicalPosition<f64>,
    /// Altura do conteúdo, medida pela página.
    height: f64,
    hidden_at: Option<Instant>,
    opens_on_release: bool,
}

impl Panel {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Nasce escondida para abrir na hora do clique.
pub fn create_window(app: &App) -> tauri::Result<()> {
    app.manage(Panel(Mutex::new(State {
        anchor: PhysicalPosition::default(),
        height: INITIAL_HEIGHT,
        hidden_at: None,
        opens_on_release: false,
    })));
    let builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::default())
        .title("Volumes do Telstar")
        .inner_size(WIDTH, INITIAL_HEIGHT)
        .decorations(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false);
    #[cfg(target_os = "linux")]
    let builder = builder.resizable(layer_shell::is_supported());
    let window = builder.build()?;
    #[cfg(target_os = "linux")]
    layer_shell::attach(&window, layer_shell::Keyboard::OnDemand)?;
    window::hide(&window)
}

pub fn press(app: &AppHandle) {
    let was_open = find(app).is_some_and(|window| window.is_visible().unwrap_or(false));
    hide(app);
    let panel = app.state::<Panel>();
    let mut state = panel.state();
    let just_closed = state.hidden_at.is_some_and(|at| at.elapsed() < CLOSED_BY_CLICK);
    state.opens_on_release = !was_open && !just_closed;
}

/// O segundo toque de um clique duplo solta o botão sem ter passado por [`press`].
pub fn release(app: &AppHandle, position: PhysicalPosition<f64>) {
    let panel = app.state::<Panel>();
    let opens = {
        let mut state = panel.state();
        state.anchor = position;
        std::mem::take(&mut state.opens_on_release)
    };
    if opens {
        open(app);
    }
}

/// Para quem abre pelo menu: não há clique no ícone que diga onde ele está.
#[cfg(target_os = "linux")]
pub fn toggle(app: &AppHandle) {
    if find(app).is_some_and(|window| window.is_visible().unwrap_or(false)) {
        return hide(app);
    }
    if let Ok(cursor) = app.cursor_position() {
        app.state::<Panel>().state().anchor = cursor;
    }
    open(app);
}

fn open(app: &AppHandle) {
    let Some(window) = find(app) else { return };
    let shown =
        place(app, &window).and_then(|()| window::show(&window)).and_then(|()| window.set_focus());
    if let Err(error) = shown {
        tracing::warn!(%error, "o painel não apareceu");
    }
}

pub fn hide(app: &AppHandle) {
    let Some(window) = find(app) else { return };
    if window.is_visible().unwrap_or(false) {
        app.state::<Panel>().state().hidden_at = Some(Instant::now());
        let _ = window::hide(&window);
    }
}

/// Acompanha o conteúdo, que cresce quando um programa novo aparece.
pub fn resize(app: &AppHandle, height: f64) {
    if !height.is_finite() {
        return;
    }
    app.state::<Panel>().state().height = height;
    let Some(window) = find(app) else { return };
    if window.is_visible().unwrap_or(false) {
        if let Err(error) = place(app, &window) {
            tracing::warn!(%error, "o painel não mudou de tamanho");
        }
    }
}

fn find(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(LABEL)
}

fn place(app: &AppHandle, window: &WebviewWindow) -> tauri::Result<()> {
    let (anchor, height) = {
        let panel = app.state::<Panel>();
        let state = panel.state();
        (state.anchor, state.height)
    };
    #[cfg(target_os = "linux")]
    if layer_shell::is_supported() {
        // O compositor não diz onde está o ícone; nos painéis comuns, é no alto à direita.
        let margin = Some(MARGIN as i32);
        layer_shell::place(window, Margins { top: margin, right: margin, ..Margins::default() })?;
        return layer_shell::resize(window, tauri::LogicalSize::new(WIDTH, height));
    }
    let monitor = match app.monitor_from_point(anchor.x, anchor.y)? {
        Some(monitor) => monitor,
        None => match app.primary_monitor()? {
            Some(monitor) => monitor,
            None => return Ok(()),
        },
    };
    let (position, size) = bounds(*monitor.work_area(), monitor.scale_factor(), anchor, height);
    // Mudar de monitor pode mudar a escala, e com ela o tamanho: ele vem por último.
    window.set_position(position)?;
    window.set_size(size)
}

/// Encostado à direita da área útil, do lado em que está a barra de tarefas.
fn bounds(
    area: PhysicalRect<i32, u32>,
    scale: f64,
    anchor: PhysicalPosition<f64>,
    height: f64,
) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let margin = (MARGIN * scale) as i32;
    let (area_width, area_height) = (area.size.width as i32, area.size.height as i32);
    let width = (WIDTH * scale) as i32;
    let height = ((height * scale).ceil() as i32).clamp(1, (area_height - 2 * margin).max(1));
    let is_at_top = anchor.y < f64::from(area.position.y + area_height / 2);
    let y = if is_at_top { margin } else { area_height - height - margin };
    let position =
        PhysicalPosition::new(area.position.x + area_width - width - margin, area.position.y + y);
    (position, PhysicalSize::new(width as u32, height as u32))
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: PhysicalRect<i32, u32> = PhysicalRect {
        position: PhysicalPosition::new(1920, 0),
        size: PhysicalSize::new(1920, 1040),
    };

    #[test]
    fn opens_next_to_the_taskbar() {
        let (position, size) = bounds(AREA, 1.0, PhysicalPosition::new(3700.0, 1060.0), 400.0);
        assert_eq!((position.x, position.y), (3456, 628));
        assert_eq!((size.width, size.height), (372, 400));

        let (position, _) = bounds(AREA, 1.0, PhysicalPosition::new(3700.0, 10.0), 400.0);
        assert_eq!(position.y, 12);
    }

    #[test]
    fn follows_the_scale_and_never_leaves_the_screen() {
        let (position, size) = bounds(AREA, 1.5, PhysicalPosition::new(3700.0, 1060.0), 2000.0);
        assert_eq!((size.width, size.height), (558, 1004));
        assert_eq!((position.x, position.y), (3264, 18));
    }
}
