//! Motor de áudio do Telstar.
//!
//! O grafo, os filtros e as decisões de captura são portáveis e testados no Linux. Só `wasapi`
//! conhece o Windows, e implementa a porta `AudioEngine` do núcleo.

pub mod atomic;
pub mod backoff;
pub mod capture_plan;
pub mod dsp;
pub mod frame;
pub mod link;
pub mod microphone;
pub mod microphone_test;
pub mod mixer;
mod noise;
pub mod output_level;
pub mod routing;
pub mod status;
pub mod system_sounds;

#[cfg(windows)]
mod wasapi;

#[cfg(windows)]
pub use crate::wasapi::{Diagnostics, LinkDiagnostics, WasapiEngine};

#[cfg(test)]
mod allocation_guard;
