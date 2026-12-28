use std::time::{Duration, Instant};

use super::{error::StreamError, worker::Worker};
use crate::{backoff::Backoff, status::RoleState};

const MAX_SILENCE: Duration = Duration::from_secs(1);

/// Mantém um fluxo aberto: reabre depois de cada queda, com espera crescente.
#[derive(Default)]
pub struct ManagedStream {
    worker: Option<Worker>,
    backoff: Backoff,
    failure: Option<StreamError>,
}

impl ManagedStream {
    pub fn maintain(&mut self, now: Instant, open: impl FnOnce() -> Worker) {
        if let Some(worker) = self.worker.take_if(|worker| worker.is_finished()) {
            if worker.pulse().has_beaten() {
                // Chegou a tocar: é uma queda nova, e não mais uma tentativa fracassada.
                self.backoff.reset();
            }
            self.backoff.record_failure(now);
            self.failure = worker.failure();
            if let Some(StreamError(reason)) = &self.failure {
                tracing::warn!(reason, "fluxo de áudio caiu");
            }
        }
        if self.worker.is_none() && self.backoff.is_ready(now) {
            self.worker = Some(open());
        }
        if self.worker.as_ref().is_some_and(|worker| worker.pulse().has_beaten()) {
            self.failure = None;
        }
    }

    pub fn failure(&self) -> Option<&StreamError> {
        self.failure.as_ref()
    }

    /// Manda parar e devolve a linha para quem quiser esperar por ela.
    pub fn close(self) -> Option<Worker> {
        self.worker.inspect(Worker::request_stop)
    }

    pub fn role_state(&self) -> RoleState {
        match (&self.failure, &self.worker) {
            (Some(StreamError(reason)), _) => RoleState::Failed(reason.clone()),
            (None, Some(worker)) => {
                RoleState::Open { pulse: worker.pulse(), max_silence: MAX_SILENCE, note: None }
            }
            (None, None) => RoleState::Failed("Abrindo o dispositivo…".into()),
        }
    }
}
