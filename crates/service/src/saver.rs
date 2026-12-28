use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use telstar_core::MixerState;

use crate::sync::lock;
use crate::StateStore;

/// Girar um botão gera dezenas de mudanças por segundo; o disco recebe só a última da janela.
const DEBOUNCE: Duration = Duration::from_millis(300);
const RETRY: Duration = Duration::from_secs(2);

/// Grava em segundo plano o estado mais recente.
pub struct Saver {
    shared: Arc<Shared>,
    worker: Option<JoinHandle<()>>,
}

struct Shared {
    queue: Mutex<Queue>,
    changed: Condvar,
    /// Travado antes de retirar da fila, para uma gravação antiga nunca cobrir uma nova.
    store: Mutex<StateStore>,
}

#[derive(Default)]
struct Queue {
    pending: Option<Pending>,
    closing: bool,
}

struct Pending {
    state: Arc<MixerState>,
    due: Instant,
}

impl Saver {
    pub fn new(store: StateStore) -> Self {
        let shared = Arc::new(Shared {
            queue: Mutex::default(),
            changed: Condvar::new(),
            store: Mutex::new(store),
        });
        let worker = thread::Builder::new()
            .name("telstar-saver".into())
            .spawn({
                let shared = shared.clone();
                move || shared.run()
            })
            .inspect_err(|error| tracing::error!(%error, "sem gravação em segundo plano"))
            .ok();
        Self { shared, worker }
    }

    pub fn schedule(&self, state: Arc<MixerState>) {
        let mut queue = lock(&self.shared.queue);
        // O prazo da primeira mudança vale para as seguintes: uma sequência longa não adia a
        // gravação para sempre.
        let due = match &queue.pending {
            Some(pending) => pending.due,
            None => Instant::now() + DEBOUNCE,
        };
        queue.pending = Some(Pending { state, due });
        self.shared.changed.notify_one();
    }

    pub fn flush(&self) {
        self.shared.write_pending();
    }
}

impl Drop for Saver {
    fn drop(&mut self) {
        lock(&self.shared.queue).closing = true;
        self.shared.changed.notify_one();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        self.flush();
    }
}

impl Shared {
    fn run(&self) {
        while self.wait_until_due() {
            self.write_pending();
        }
    }

    /// Falso quando é hora de encerrar.
    fn wait_until_due(&self) -> bool {
        let mut queue = lock(&self.queue);
        loop {
            if queue.closing {
                return false;
            }
            let wait = queue
                .pending
                .as_ref()
                .map(|pending| pending.due.saturating_duration_since(Instant::now()));
            queue = match wait {
                Some(Duration::ZERO) => return true,
                Some(wait) => {
                    self.changed.wait_timeout(queue, wait).unwrap_or_else(PoisonError::into_inner).0
                }
                None => self.changed.wait(queue).unwrap_or_else(PoisonError::into_inner),
            };
        }
    }

    fn write_pending(&self) {
        let store = lock(&self.store);
        let Some(Pending { state, .. }) = lock(&self.queue).pending.take() else {
            return;
        };
        if let Err(error) = store.save(&state) {
            tracing::error!(%error, "não foi possível gravar o estado");
            let due = Instant::now() + RETRY;
            lock(&self.queue).pending.get_or_insert(Pending { state, due });
        }
    }
}
