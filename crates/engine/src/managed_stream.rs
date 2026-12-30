//! Fluxos que se reabrem sozinhos, qualquer que seja o sistema de som por baixo.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use crate::{
    backoff::Backoff,
    status::{Pulse, RoleState},
    stream_error::StreamError,
};

const MAX_SILENCE: Duration = Duration::from_secs(1);

/// Um fluxo aberto no sistema de som.
pub trait AudioStream {
    fn is_finished(&self) -> bool;

    fn pulse(&self) -> Arc<Pulse>;

    fn failure(&self) -> Option<StreamError>;

    fn request_stop(&self);
}

/// Mantém um fluxo aberto: reabre depois de cada queda, com espera crescente.
pub struct ManagedStream<S> {
    stream: Option<S>,
    backoff: Backoff,
    failure: Option<StreamError>,
}

impl<S> Default for ManagedStream<S> {
    fn default() -> Self {
        Self { stream: None, backoff: Backoff::default(), failure: None }
    }
}

impl<S: AudioStream> ManagedStream<S> {
    pub fn maintain(&mut self, now: Instant, open: impl FnOnce() -> S) {
        if let Some(stream) = self.stream.take_if(|stream| stream.is_finished()) {
            if stream.pulse().has_beaten() {
                // Chegou a tocar: é uma queda nova, e não mais uma tentativa fracassada.
                self.backoff.reset();
            }
            self.backoff.record_failure(now);
            self.failure = stream.failure();
            if let Some(StreamError(reason)) = &self.failure {
                tracing::warn!(reason, "fluxo de áudio caiu");
            }
        }
        if self.stream.is_none() && self.backoff.is_ready(now) {
            self.stream = Some(open());
        }
        if self.has_played() {
            self.failure = None;
        }
    }

    /// O fluxo aberto agora já trocou som com o dispositivo.
    pub fn has_played(&self) -> bool {
        self.stream.as_ref().is_some_and(|stream| stream.pulse().has_beaten())
    }

    pub fn failure(&self) -> Option<&StreamError> {
        self.failure.as_ref()
    }

    /// Manda parar e devolve o fluxo para quem quiser esperar por ele.
    pub fn close(self) -> Option<S> {
        self.stream.inspect(S::request_stop)
    }

    pub fn role_state(&self) -> RoleState {
        match (&self.failure, &self.stream) {
            (Some(StreamError(reason)), _) => RoleState::Failed(reason.clone()),
            (None, Some(stream)) => {
                RoleState::Open { pulse: stream.pulse(), max_silence: MAX_SILENCE, note: None }
            }
            (None, None) => RoleState::Failed("Abrindo o dispositivo…".into()),
        }
    }
}

/// Fluxo de um papel, preso ao dispositivo escolhido.
pub struct DeviceSlot<D, S> {
    pub device: Option<D>,
    pub stream: ManagedStream<S>,
}

impl<D, S> Default for DeviceSlot<D, S> {
    fn default() -> Self {
        Self { device: None, stream: ManagedStream::default() }
    }
}

impl<D: Clone + PartialEq, S: AudioStream> DeviceSlot<D, S> {
    /// Troca o dispositivo. Devolve o fluxo anterior, já mandado parar.
    pub fn assign(&mut self, device: Option<&D>) -> Option<S> {
        if self.device.as_ref() == device {
            return None;
        }
        self.device = device.cloned();
        std::mem::take(&mut self.stream).close()
    }

    pub fn maintain(&mut self, now: Instant, open: impl FnOnce(D) -> S) {
        if let Some(device) = &self.device {
            self.stream.maintain(now, || open(device.clone()));
        }
    }

    pub fn role_state(&self) -> RoleState {
        match self.device {
            Some(_) => self.stream.role_state(),
            None => RoleState::Unassigned,
        }
    }
}
