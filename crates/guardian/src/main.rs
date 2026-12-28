#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    guardian::windows::run()
}

#[cfg(not(windows))]
fn main() {
    println!("O vigia do Telstar só funciona no Windows.");
}
