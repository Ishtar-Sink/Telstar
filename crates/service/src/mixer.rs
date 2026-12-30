use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};

use telstar_core::{AudioEngine, Command, CommandError, LevelFeedback, MixerState, MuteCue};
use tokio::sync::broadcast;

use crate::saver::Saver;
use crate::sync::lock;
use crate::StateStore;

/// Um cliente HTTP mais lento que isto pula para os estados mais recentes.
const STATE_BACKLOG: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandOrigin {
    /// A janela do mixer: o usuário já vê o controle se mover.
    Interface,
    /// A API local: a sobreposição mostra a mudança.
    Controller,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ServiceEvent {
    StateChanged(Arc<MixerState>),
    LevelFeedback(LevelFeedback),
}

pub struct MixerService {
    engine: Arc<dyn AudioEngine>,
    /// Motor e assinantes são avisados com o cadeado preso, para verem as mudanças na mesma ordem.
    live: Mutex<Live>,
    saver: Saver,
}

struct Live {
    state: Arc<MixerState>,
    subscribers: Vec<Sender<ServiceEvent>>,
    states: broadcast::Sender<Arc<MixerState>>,
}

impl MixerService {
    pub fn new(engine: Arc<dyn AudioEngine>, store: StateStore) -> Arc<Self> {
        let saved = store.load();
        let mut state = saved.clone();
        state.devices.adopt(engine.own_devices());
        let saver = Saver::new(store);
        let is_new = state != saved;
        let state = Arc::new(state);
        engine.sync(&state);
        if is_new {
            // O vigia lê a entrada dos programas no arquivo.
            saver.schedule(state.clone());
        }
        Arc::new(Self {
            engine,
            live: Mutex::new(Live {
                state,
                subscribers: Vec::new(),
                states: broadcast::channel(STATE_BACKLOG).0,
            }),
            saver,
        })
    }

    pub fn execute(
        &self,
        command: Command,
        origin: CommandOrigin,
    ) -> Result<MixerState, CommandError> {
        let mut live = lock(&self.live);
        let mut next = MixerState::clone(&live.state);
        let feedback = next.apply(command)?;
        let next = Arc::new(next);
        let previous = std::mem::replace(&mut live.state, next.clone());

        self.engine.sync(&next);
        self.play_cue(&previous, &next);
        if previous != next {
            self.saver.schedule(next.clone());
            live.publish_state();
        }
        if let (Some(feedback), CommandOrigin::Controller) = (feedback, origin) {
            live.publish(ServiceEvent::LevelFeedback(feedback));
        }
        Ok(MixerState::clone(&next))
    }

    pub fn state(&self) -> MixerState {
        MixerState::clone(&lock(&self.live).state)
    }

    pub fn engine(&self) -> &Arc<dyn AudioEngine> {
        &self.engine
    }

    /// Só o que mudar daqui em diante. O laço sobre o receptor termina com o serviço.
    pub fn subscribe(&self) -> Receiver<ServiceEvent> {
        let (sender, receiver) = mpsc::channel();
        lock(&self.live).subscribers.push(sender);
        receiver
    }

    /// Grava já o que estiver pendente. Para usar ao encerrar.
    pub fn flush(&self) {
        self.saver.flush();
    }

    /// O estado atual e os próximos, sem lacuna entre um e outro.
    pub(crate) fn follow_states(&self) -> (Arc<MixerState>, broadcast::Receiver<Arc<MixerState>>) {
        let live = lock(&self.live);
        (live.state.clone(), live.states.subscribe())
    }

    fn play_cue(&self, previous: &MixerState, next: &MixerState) {
        let muted = is_microphone_muted(next);
        if !next.overlay.cue_enabled || muted == is_microphone_muted(previous) {
            return;
        }
        let cue = if muted { MuteCue::Muted } else { MuteCue::Unmuted };
        self.engine.play_cue(cue, next.overlay.cue_volume.clamp(0.0, 1.0));
    }
}

impl Live {
    fn publish_state(&mut self) {
        // Sem clientes conectados o envio falha, e isso é o normal.
        let _ = self.states.send(self.state.clone());
        self.publish(ServiceEvent::StateChanged(self.state.clone()));
    }

    fn publish(&mut self, event: ServiceEvent) {
        self.subscribers.retain(|subscriber| subscriber.send(event.clone()).is_ok());
    }
}

fn is_microphone_muted(state: &MixerState) -> bool {
    state.microphone_channel().is_some_and(|channel| channel.levels.stream.muted)
}
