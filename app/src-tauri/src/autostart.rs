use std::io::{self, ErrorKind};

use tauri::AppHandle;

/// Registra ou remove o app na lista de programas que abrem com a sessão, só para este usuário.
pub fn apply(app: &AppHandle, enabled: bool) {
    if let Err(error) = write(app, enabled) {
        tracing::warn!(%error, "o início com o sistema não foi atualizado");
    }
}

#[cfg(windows)]
fn write(_: &AppHandle, enabled: bool) -> io::Result<()> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};

    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const VALUE: &str = "Telstar";

    let (run, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN_KEY)?;
    if enabled {
        let app = std::env::current_exe()?;
        return run.set_value(VALUE, &format!("\"{}\" --hidden", app.display()));
    }
    ignore_missing(run.delete_value(VALUE))
}

#[cfg(target_os = "linux")]
fn write(app: &AppHandle, enabled: bool) -> io::Result<()> {
    use std::fs;
    use tauri::Manager;

    let folder = app.path().config_dir().map_err(io::Error::other)?.join("autostart");
    let entry = folder.join("dev.ishtarsink.telstar.desktop");
    if !enabled {
        return ignore_missing(fs::remove_file(entry));
    }
    let app = std::env::current_exe()?;
    let app = app.display();
    fs::create_dir_all(folder)?;
    // Com `TryExec`, o sistema ignora o arquivo depois que o app é desinstalado.
    let content = format!(
        "[Desktop Entry]\nType=Application\nName=Telstar\nIcon=telstar\nTryExec={app}\n\
         Exec=\"{app}\" --hidden\n"
    );
    fs::write(entry, content)
}

fn ignore_missing(removed: io::Result<()>) -> io::Result<()> {
    match removed {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
