//! Mantém o estado do mixer: aplica comandos, sincroniza o motor, grava e avisa quem escuta.

pub mod api;
mod mixer;
mod saver;
mod store;
mod sync;

pub use mixer::{CommandOrigin, MixerService, ServiceEvent};
pub use store::StateStore;
