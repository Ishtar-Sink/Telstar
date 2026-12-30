use std::{env::consts::EXE_SUFFIX, process::Command};

/// Marca posta pelo vigia ao abrir o app.
const GUARDED_VARIABLE: &str = "TELSTAR_GUARDED";
const GUARDIAN_EXECUTABLE: &str = "telstar-guardian";

/// Aberto direto pela pessoa, o app chama o vigia e sai: assim nenhum atalho roda sem a proteção
/// que devolve o som às caixas. Sem o vigia ao lado (desenvolvimento), o app segue sozinho.
pub fn hand_over() -> bool {
    if std::env::var_os(GUARDED_VARIABLE).is_some() {
        return false;
    }
    let Some(guardian) = std::env::current_exe()
        .ok()
        .map(|app| app.with_file_name(format!("{GUARDIAN_EXECUTABLE}{EXE_SUFFIX}")))
        .filter(|path| path.exists())
    else {
        return false;
    };
    Command::new(guardian).args(std::env::args_os().skip(1)).spawn().is_ok()
}
