//! O vigia do Telstar. As decisões não conhecem o sistema: [`supervisor`] cuida do app,
//! [`switch`] da saída padrão, e [`guardian`] junta os dois por trás das portas de [`ports`].
//! [`runtime`] é o laço, com os adaptadores de cada sistema em `windows` e `linux`.

pub mod app_process;
pub mod files;
pub mod guardian;
pub mod health;
#[cfg(target_os = "linux")]
pub mod linux;
pub mod log;
pub mod ports;
pub mod record;
pub mod runtime;
pub mod settings;
pub mod supervisor;
pub mod switch;
#[cfg(windows)]
pub mod windows;
