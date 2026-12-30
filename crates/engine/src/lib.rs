//! Motor de áudio do Telstar.
//!
//! O grafo, os filtros e as decisões de captura são portáveis. `wasapi` conhece o Windows e
//! `pipewire`, o Linux; cada um implementa a porta `AudioEngine` do núcleo.
//!
//! `pipewire` precisa da biblioteca do PipeWire para compilar, então fica atrás do recurso
//! `pipewire`, desligado por padrão.

pub mod atomic;
pub mod backoff;
pub mod capture_plan;
pub mod dsp;
pub mod frame;
pub mod graph;
pub mod link;
pub mod managed_stream;
pub mod microphone;
pub mod microphone_test;
pub mod mixer;
mod noise;
pub mod output_level;
pub mod routing;
pub mod shared;
pub mod status;
pub mod stream_error;
pub mod system_sounds;

#[cfg(windows)]
mod wasapi;

#[cfg(windows)]
pub use crate::wasapi::WasapiEngine;

pub use crate::graph::{Diagnostics, LinkDiagnostics};

#[cfg(all(target_os = "linux", feature = "pipewire"))]
mod pipewire;

#[cfg(all(target_os = "linux", feature = "pipewire"))]
pub use crate::pipewire::PipewireEngine;

#[cfg(test)]
mod allocation_guard;
