//! O vigia do Telstar. As decisões não conhecem o Windows: [`supervisor`] cuida do app,
//! [`switch`] da saída padrão, e [`guardian`] junta os dois por trás das portas de [`ports`].

pub mod files;
pub mod guardian;
pub mod health;
pub mod log;
pub mod ports;
pub mod record;
pub mod settings;
pub mod supervisor;
pub mod switch;
#[cfg(windows)]
pub mod windows;
