//! Saúde de cada papel, calculada na hora da consulta a partir de sinais de vida.

use std::{
    sync::{
        atomic::{AtomicU64, Ordering::Relaxed},
        Arc, Mutex, PoisonError,
    },
    time::{Duration, Instant},
};

use telstar_core::{DeviceRole, EngineStatus, StreamHealth, StreamStatus};

use crate::noise;

const ROLES: [DeviceRole; 6] = [
    DeviceRole::Sink,
    DeviceRole::Monitor,
    DeviceRole::Stream,
    DeviceRole::Microphone,
    DeviceRole::VirtualMicrophone,
    DeviceRole::Calls,
];

/// Sinal de vida: guarda quando o som passou pela última vez.
#[derive(Debug)]
pub struct Pulse {
    created_at: Instant,
    /// Milissegundos desde a criação, mais um; zero é "nunca".
    last_beat: AtomicU64,
}

impl Default for Pulse {
    fn default() -> Self {
        Self { created_at: Instant::now(), last_beat: AtomicU64::new(0) }
    }
}

impl Pulse {
    pub fn beat(&self) {
        self.last_beat.store(self.elapsed_ms() + 1, Relaxed);
    }

    pub fn has_beaten(&self) -> bool {
        self.last_beat.load(Relaxed) > 0
    }

    pub fn is_alive(&self, max_silence: Duration) -> bool {
        let last_beat = self.last_beat.load(Relaxed);
        last_beat > 0 && u128::from(self.elapsed_ms() + 1 - last_beat) <= max_silence.as_millis()
    }

    fn elapsed_ms(&self) -> u64 {
        self.created_at.elapsed().as_millis() as u64
    }
}

#[derive(Clone, Debug, Default)]
pub enum RoleState {
    #[default]
    Unassigned,
    Failed(String),
    Open {
        pulse: Arc<Pulse>,
        /// Sem pulso por mais tempo que isto, o fluxo não conta como funcionando.
        max_silence: Duration,
        note: Option<String>,
    },
}

impl RoleState {
    fn health(&self) -> (StreamHealth, Option<String>) {
        match self {
            Self::Unassigned => (StreamHealth::Unassigned, None),
            Self::Failed(reason) => (StreamHealth::Failed, Some(reason.clone())),
            Self::Open { pulse, max_silence, note } if pulse.is_alive(*max_silence) => {
                (StreamHealth::Running, note.clone())
            }
            Self::Open { pulse, .. } if pulse.has_beaten() => {
                (StreamHealth::Failed, Some("O dispositivo parou de responder.".into()))
            }
            Self::Open { .. } => (StreamHealth::Failed, Some("Abrindo o dispositivo…".into())),
        }
    }
}

#[derive(Debug, Default)]
pub struct StatusBoard {
    states: Mutex<[RoleState; ROLES.len()]>,
}

impl StatusBoard {
    pub fn set(&self, role: DeviceRole, state: RoleState) {
        let index = ROLES.iter().position(|other| *other == role);
        let mut states = self.states.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(slot) = index.and_then(|index| states.get_mut(index)) {
            *slot = state;
        }
    }

    pub fn report(&self) -> EngineStatus {
        let states = self.states.lock().unwrap_or_else(PoisonError::into_inner);
        let streams = ROLES
            .iter()
            .zip(states.iter())
            .map(|(role, state)| {
                let (health, detail) = state.health();
                StreamStatus { role: *role, health, detail }
            })
            .collect();
        EngineStatus { streams, nvidia_filter: noise::nvidia::health() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(pulse: &Arc<Pulse>, max_silence: Duration) -> RoleState {
        RoleState::Open { pulse: pulse.clone(), max_silence, note: None }
    }

    #[test]
    fn is_audible_only_while_buffers_are_moving() {
        let board = StatusBoard::default();
        assert!(!board.report().is_audible());

        let sink = Arc::new(Pulse::default());
        let monitor = Arc::new(Pulse::default());
        board.set(DeviceRole::Sink, open(&sink, Duration::from_secs(5)));
        board.set(DeviceRole::Monitor, open(&monitor, Duration::from_millis(30)));
        sink.beat();
        assert!(!board.report().is_audible(), "a saída ainda não tocou nada");

        monitor.beat();
        assert!(board.report().is_audible());

        std::thread::sleep(Duration::from_millis(60));
        assert!(!board.report().is_audible(), "a saída travou");
    }

    #[test]
    fn a_failure_explains_itself() {
        let board = StatusBoard::default();
        board.set(DeviceRole::Stream, RoleState::Failed("motivo".into()));
        let status = board.report();
        let stream = status.streams.iter().find(|it| it.role == DeviceRole::Stream).unwrap();
        assert_eq!(stream.health, StreamHealth::Failed);
        assert_eq!(stream.detail.as_deref(), Some("motivo"));
    }
}
