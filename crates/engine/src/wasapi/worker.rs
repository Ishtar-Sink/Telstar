//! Linha de áudio: prioridade, COM, sinal de vida e parada.

use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        Arc, Mutex, PoisonError,
    },
    thread::JoinHandle,
    time::Instant,
};

use ::wasapi::WasapiError;
use windows_sys::{
    w,
    Win32::{
        Foundation::HANDLE,
        System::Threading::{AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW},
    },
};

use super::error::StreamError;
use crate::{managed_stream::AudioStream, status::Pulse};

/// Tempo máximo sem conferir o pedido de parada.
pub const POLL_MS: u32 = 100;

#[derive(Default)]
pub struct WorkerContext {
    stop: AtomicBool,
    pub pulse: Arc<Pulse>,
    failure: Mutex<Option<StreamError>>,
}

impl WorkerContext {
    pub fn should_stop(&self) -> bool {
        self.stop.load(Relaxed)
    }
}

pub struct Worker {
    context: Arc<WorkerContext>,
    thread: Option<JoinHandle<()>>,
}

impl Worker {
    pub fn spawn(
        name: &str,
        body: impl FnOnce(&WorkerContext) -> Result<(), StreamError> + Send + 'static,
    ) -> Self {
        let context = Arc::new(WorkerContext::default());
        let thread_context = context.clone();
        let spawned = std::thread::Builder::new()
            .name(name.into())
            .spawn(move || thread_context.record(run(&thread_context, body)));
        let thread = match spawned {
            Ok(thread) => Some(thread),
            Err(error) => {
                context.record(Err(format!("Sem recursos para abrir o som: {error}").into()));
                None
            }
        };
        Self { context, thread }
    }

    /// Espera até `deadline`. Uma chamada do Windows que nunca volta não pode prender o app.
    pub fn join_until(mut self, deadline: Instant) {
        self.request_stop();
        while !self.is_finished() && Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        if self.is_finished() {
            if let Some(thread) = self.thread.take() {
                let _ = thread.join();
            }
        }
    }
}

impl AudioStream for Worker {
    fn is_finished(&self) -> bool {
        self.thread.as_ref().is_none_or(JoinHandle::is_finished)
    }

    fn pulse(&self) -> Arc<Pulse> {
        self.context.pulse.clone()
    }

    fn failure(&self) -> Option<StreamError> {
        self.context.failure.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn request_stop(&self) {
        self.context.stop.store(true, Relaxed);
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.request_stop();
    }
}

impl WorkerContext {
    fn record(&self, result: Result<(), StreamError>) {
        if let Err(error) = result {
            *self.failure.lock().unwrap_or_else(PoisonError::into_inner) = Some(error);
        }
    }
}

fn run(
    context: &WorkerContext,
    body: impl FnOnce(&WorkerContext) -> Result<(), StreamError>,
) -> Result<(), StreamError> {
    enter_com()?;
    let _priority = AudioPriority::raise();
    catch_unwind(AssertUnwindSafe(|| body(context)))
        .unwrap_or_else(|_| Err(StreamError("Erro interno na linha de áudio.".into())))
}

/// Coloca a linha atual no modo do COM que todo o motor usa.
pub fn enter_com() -> Result<(), StreamError> {
    windows_core::init_mta().map_err(WasapiError::from)?;
    Ok(())
}

/// Prioridade "Pro Audio" do Windows enquanto existir.
struct AudioPriority(HANDLE);

impl AudioPriority {
    fn raise() -> Option<Self> {
        let mut task_index = 0;
        // SAFETY: o nome é um literal UTF-16 terminado em zero e `task_index` vive durante a
        // chamada.
        let handle = unsafe { AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut task_index) };
        if handle.is_null() {
            tracing::warn!("o Windows recusou a prioridade de áudio; o som pode falhar sob carga");
            return None;
        }
        Some(Self(handle))
    }
}

impl Drop for AudioPriority {
    fn drop(&mut self) {
        // SAFETY: o identificador veio de `AvSetMmThreadCharacteristicsW` nesta mesma linha e só é
        // devolvido aqui.
        unsafe { AvRevertMmThreadCharacteristics(self.0) };
    }
}
