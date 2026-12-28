//! Janela invisível que recebe o aviso de desligamento ou logoff do Windows.

use std::cell::RefCell;
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::Duration;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::SetProcessShutdownParameters;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassW,
    WINDOW_EX_STYLE, WM_ENDSESSION, WM_QUERYENDSESSION, WNDCLASSW, WS_OVERLAPPED,
};
use windows_core::{w, Result};

use crate::log;

/// O Windows encerra à força quem demora 5 s para responder.
const FALLBACK_TIMEOUT: Duration = Duration::from_secs(3);
/// Acima do padrão, 0x280: o vigia é avisado antes do app e devolve o som com ele ainda vivo.
const SHUTDOWN_LEVEL: u32 = 0x300;

pub enum SessionEvent {
    /// O Windows só segue depois de `done` ou do prazo.
    Ending { done: Sender<()> },
    /// Outro programa cancelou o desligamento.
    Kept,
}

type Handler = Box<dyn Fn(SessionEvent)>;

thread_local! {
    static HANDLER: RefCell<Option<Handler>> = const { RefCell::new(None) };
}

pub fn watch(handler: impl Fn(SessionEvent) + Send + 'static) {
    let spawned = thread::Builder::new().spawn(move || {
        HANDLER.set(Some(Box::new(handler)));
        if let Err(error) = run_window() {
            log::write(&format!("sem aviso de desligamento: {error}"));
        }
    });
    if let Err(error) = spawned {
        log::write(&format!("sem aviso de desligamento: {error}"));
    }
}

fn run_window() -> Result<()> {
    let class = w!("TelstarGuardianSession");
    // SAFETY: as strings são constantes terminadas em zero, `on_message` tem a assinatura exigida
    // e existe durante todo o processo, e a janela é criada e atendida nesta mesma thread. Não é
    // uma janela só de mensagens porque essas não recebem o aviso de fim de sessão.
    unsafe {
        SetProcessShutdownParameters(SHUTDOWN_LEVEL, 0)?;
        let module = GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(on_message),
            hInstance: module,
            lpszClassName: class,
            ..Default::default()
        });
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class,
            w!("Telstar"),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(module),
            None,
        )?;
        let mut message = Default::default();
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            DispatchMessageW(&message);
        }
    }
    Ok(())
}

extern "system" fn on_message(
    window: HWND,
    message: u32,
    parameter: WPARAM,
    detail: LPARAM,
) -> LRESULT {
    match message {
        WM_QUERYENDSESSION => {
            give_sound_back();
            LRESULT(1)
        }
        WM_ENDSESSION => {
            // Um encerramento forçado pode pular a pergunta; repetir não faz mal.
            if parameter.0 != 0 {
                give_sound_back();
            } else {
                notify(SessionEvent::Kept);
            }
            LRESULT(0)
        }
        // SAFETY: repassa ao Windows exatamente o que ele entregou.
        _ => unsafe { DefWindowProcW(window, message, parameter, detail) },
    }
}

fn give_sound_back() {
    let (done, finished) = mpsc::channel();
    notify(SessionEvent::Ending { done });
    let _ = finished.recv_timeout(FALLBACK_TIMEOUT);
}

fn notify(event: SessionEvent) {
    HANDLER.with_borrow(|handler| {
        if let Some(handler) = handler {
            handler(event);
        }
    });
}
