//! Prova do motor do Linux com um servidor de som próprio, sem placa de som e sem tocar nada.
//!
//! `dbus-run-session -- cargo run -p telstar-engine --features pipewire --example linux_engine`
//!
//! Precisa de `pipewire`, `wireplumber`, `pw-cat`, `pw-cli`, `pw-link` e `pw-metadata`. O servidor
//! roda numa pasta temporária e não alcança o da sessão do usuário.

#[cfg(target_os = "linux")]
mod proof;
#[cfg(target_os = "linux")]
mod server;
#[cfg(target_os = "linux")]
mod signal;

#[cfg(target_os = "linux")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    proof::run()
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("Este teste usa o PipeWire.");
}
