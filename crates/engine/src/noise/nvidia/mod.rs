//! Redução de ruído da NVIDIA, que roda na placa de vídeo.
//!
//! O componente (NVIDIA Audio Effects SDK) não vem com o Telstar: o usuário o instala à parte, e o
//! motor só o abre se o encontrar. Nada passa pelo programa NVIDIA Broadcast.

#[cfg(windows)]
mod library;
#[cfg(not(windows))]
#[path = "absent.rs"]
mod library;

use std::{
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        mpsc::{self, Receiver, TryRecvError},
    },
    thread,
};

use telstar_core::OptionalFilter;

use self::library::Effect;
use super::Voice;

static HAS_FAILED: AtomicBool = AtomicBool::new(false);

pub fn health() -> OptionalFilter {
    if !library::is_installed() {
        OptionalFilter::Missing
    } else if HAS_FAILED.load(Relaxed) {
        OptionalFilter::Failed
    } else {
        OptionalFilter::Installed
    }
}

#[derive(Default)]
enum State {
    #[default]
    Resting,
    Opening(Receiver<Effect>),
    Running {
        effect: Effect,
        blocks: usize,
    },
    /// Só tenta de novo depois de um descanso.
    Failed,
}

#[derive(Default)]
pub struct Nvidia {
    state: State,
}

impl Nvidia {
    /// Medido no filtro 1.6.1, em 48 kHz.
    pub const DELAY: usize = 7;

    /// Fecha o filtro e libera a memória da placa.
    pub fn rest(&mut self) {
        if let State::Running { effect, .. } = std::mem::take(&mut self.state) {
            // Fechar leva alguns milissegundos, que a linha do microfone não precisa gastar.
            thread::spawn(move || effect.close());
        }
    }

    /// Nada sai enquanto o filtro abre e a primeira voz não o atravessa.
    pub fn process(&mut self, input: &Voice) -> Option<Voice> {
        match &mut self.state {
            State::Resting => self.state = State::Opening(open()),
            State::Opening(opened) => match opened.try_recv() {
                Ok(effect) => self.state = State::Running { effect, blocks: 0 },
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => self.state = State::Failed,
            },
            State::Running { effect, blocks } => match effect.run(input) {
                Ok(voice) => {
                    *blocks += 1;
                    return (*blocks > Self::DELAY).then_some(voice);
                }
                Err(reason) => {
                    report_failure(&reason);
                    self.state = State::Failed;
                }
            },
            State::Failed => {}
        }
        None
    }
}

/// Abre em segundo plano: leva 0,3 s, e até meio minuto na primeira vez no computador.
fn open() -> Receiver<Effect> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || match Effect::open() {
        Ok(effect) => {
            HAS_FAILED.store(false, Relaxed);
            let _ = sender.send(effect);
        }
        Err(reason) => report_failure(&reason),
    });
    receiver
}

fn report_failure(reason: &str) {
    HAS_FAILED.store(true, Relaxed);
    tracing::warn!(reason, "o filtro da NVIDIA não funcionou");
}
