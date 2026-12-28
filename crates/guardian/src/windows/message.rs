use windows::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, MB_ICONWARNING, MB_OK, MB_SETFOREGROUND,
};
use windows_core::{w, HSTRING};

/// Só volta quando o usuário fechar o aviso.
pub fn show_warning(text: &str) {
    let text = HSTRING::from(text);
    // SAFETY: as duas strings terminam em zero e vivem até o fim da chamada.
    unsafe { MessageBoxW(None, &text, w!("Telstar"), MB_OK | MB_ICONWARNING | MB_SETFOREGROUND) };
}
