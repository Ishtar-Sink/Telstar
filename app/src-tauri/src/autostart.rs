/// Registra ou remove o app na lista de programas que abrem com o Windows, só para este usuário.
#[cfg(windows)]
pub fn apply(enabled: bool) {
    if let Err(error) = write(enabled) {
        tracing::warn!(%error, "o início com o Windows não foi atualizado");
    }
}

#[cfg(windows)]
fn write(enabled: bool) -> std::io::Result<()> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};

    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const VALUE: &str = "Telstar";

    let (run, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN_KEY)?;
    if enabled {
        let app = std::env::current_exe()?;
        return run.set_value(VALUE, &format!("\"{}\" --hidden", app.display()));
    }
    match run.delete_value(VALUE) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

#[cfg(not(windows))]
pub fn apply(_enabled: bool) {}
