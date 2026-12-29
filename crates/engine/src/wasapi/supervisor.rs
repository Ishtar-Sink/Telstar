//! Leva os fluxos abertos ao que o estado pede, de tempos em tempos e a cada mudança.

use std::{
    collections::{BTreeMap, HashMap},
    sync::{
        mpsc::{Receiver, RecvTimeoutError},
        Arc, PoisonError,
    },
    time::{Duration, Instant},
};

use telstar_core::{AudioApplication, DeviceId, DeviceRole, Devices};

use super::{
    capture, devices,
    error::StreamError,
    graph::Graph,
    hidden_session::{HiddenSessions, HIDDEN_SESSION},
    managed_stream::ManagedStream,
    process::{display_name, ProcessSnapshot},
    render,
    sink::SinkWatcher,
    worker::{enter_com, Worker},
    Shared,
};
use crate::{
    capture_plan::{plan_captures, CapturePlan, ProcessInfo, ProcessKey, ProcessTable},
    routing::{Output, SourceKind},
    status::{Pulse, RoleState},
    system_sounds,
};

const INTERVAL: Duration = Duration::from_millis(500);
const SHUTDOWN_LIMIT: Duration = Duration::from_secs(2);
/// Várias rodadas: uma consulta lenta não pode parecer um cabo quebrado.
const SINK_MAX_SILENCE: Duration = Duration::from_secs(3);

/// Programa que toca, ou pode tocar, na entrada.
struct Program {
    process: ProcessInfo,
    is_active: bool,
}

/// Fluxo de um papel, preso ao dispositivo escolhido.
#[derive(Default)]
struct DeviceSlot {
    device: Option<DeviceId>,
    stream: ManagedStream,
}

pub struct Supervisor {
    shared: Arc<Shared>,
    graph: Graph,
    outputs: [DeviceSlot; 3],
    microphone: DeviceSlot,
    hidden_sessions: HiddenSessions,
    sink: SinkWatcher,
    sink_pulse: Arc<Pulse>,
    captures: HashMap<ProcessKey, (ProcessInfo, ManagedStream)>,
    display_names: HashMap<ProcessKey, String>,
    /// Fluxos dispensados que ainda estão fechando.
    closing: Vec<Worker>,
}

impl Supervisor {
    pub fn new(shared: Arc<Shared>, graph: Graph) -> Self {
        Self {
            shared,
            graph,
            outputs: Default::default(),
            microphone: DeviceSlot::default(),
            hidden_sessions: HiddenSessions::default(),
            sink: SinkWatcher::default(),
            sink_pulse: Arc::default(),
            captures: HashMap::new(),
            display_names: HashMap::new(),
            closing: Vec::new(),
        }
    }

    pub fn run(mut self, wakes: &Receiver<()>) {
        if let Err(StreamError(reason)) = enter_com() {
            tracing::error!(reason, "o supervisor de áudio não iniciou");
            self.shared.status.set(DeviceRole::Sink, RoleState::Failed(reason));
            return;
        }
        loop {
            self.reconcile();
            match wakes.recv_timeout(INTERVAL) {
                Ok(()) => while wakes.try_recv().is_ok() {},
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        self.shut_down();
    }

    fn reconcile(&mut self) {
        let devices = self.shared.routing.devices();
        let now = Instant::now();
        self.hidden_sessions.maintain(&devices);
        self.reconcile_outputs(&devices, now);
        self.reconcile_microphone(&devices, now);
        self.reconcile_sink(&devices, now);
        self.graph.collect_finished();
        self.closing.retain(|worker| !worker.is_finished());
    }

    fn reconcile_outputs(&mut self, devices: &Devices, now: Instant) {
        for (lane, slot) in self.graph.lanes.iter().zip(&mut self.outputs) {
            let role = lane.output.role();
            let wanted = devices.get(role);
            let is_loop = wanted.is_some() && wanted == devices.sink.as_ref();
            self.closing.extend(slot.assign(wanted.filter(|_| !is_loop)));
            // No mixer do Windows, só faz sentido o volume do que o usuário ouve.
            let session = (lane.output != Output::Monitor).then_some(HIDDEN_SESSION);
            slot.maintain(now, |device| {
                let (mixer, dry_outs) = (lane.mixer.clone(), lane.dry_outs.clone());
                let (output, routing) = (lane.output, self.shared.routing.clone());
                Worker::spawn("telstar-output", move |context| {
                    render::run(&device, session, &mixer, &dry_outs, context, || {
                        if output == Output::Monitor {
                            routing.start_monitor(&device);
                        }
                    })
                })
            });
            let state = if is_loop {
                RoleState::Failed(
                    "Este é o mesmo dispositivo da entrada dos programas, e o som ficaria em \
                     círculo. Escolha outro."
                        .into(),
                )
            } else {
                slot.role_state()
            };
            self.shared.status.set(role, state);
        }
    }

    fn reconcile_microphone(&mut self, devices: &Devices, now: Instant) {
        let slot = &mut self.microphone;
        self.closing.extend(slot.assign(devices.microphone.as_ref()));
        slot.maintain(now, |device| {
            let feed = self.graph.add_source(&self.shared, &SourceKind::Microphone);
            let test_feed = self.graph.add_source(&self.shared, &SourceKind::MicrophoneTest);
            let settings = self.shared.microphone.clone();
            let test = self.shared.microphone_test.clone();
            Worker::spawn("telstar-microphone", move |context| {
                capture::run_microphone(&device, settings, test, feed, test_feed, context)
            })
        });
        self.shared.status.set(DeviceRole::Microphone, slot.role_state());
    }

    fn reconcile_sink(&mut self, devices: &Devices, now: Instant) {
        let Some(id) = &devices.sink else {
            self.reconcile_captures(CapturePlan::default(), now);
            self.publish_applications(Vec::new());
            self.shared.status.set(DeviceRole::Sink, RoleState::Unassigned);
            return;
        };
        match self.find_programs(id) {
            Ok((programs, plan)) => {
                self.sink_pulse.beat();
                let unavailable = plan.unavailable.clone();
                self.reconcile_captures(plan, now);
                self.publish_applications(programs);
                let state = RoleState::Open {
                    pulse: self.sink_pulse.clone(),
                    max_silence: SINK_MAX_SILENCE,
                    note: self.capture_note(&unavailable),
                };
                self.shared.status.set(DeviceRole::Sink, state);
            }
            // As capturas em curso seguem: elas não dependem da lista e o erro pode ser passageiro.
            Err(StreamError(reason)) => {
                self.shared.status.set(DeviceRole::Sink, RoleState::Failed(reason));
            }
        }
    }

    fn find_programs(
        &mut self,
        sink: &DeviceId,
    ) -> Result<(Vec<Program>, CapturePlan), StreamError> {
        let sessions = self.sink.sessions(sink)?;
        let processes = ProcessSnapshot::take()
            .map_err(|error| StreamError(format!("Falha ao listar os programas: {error}")))?;
        let own_id = std::process::id();
        let hosts =
            system_sounds::hosts_to_capture(sink, devices::default_output().as_deref(), &processes);
        let ids = sessions.iter().map(|session| session.process).chain(hosts.clone()).collect();
        let plan = plan_captures(&ids, own_id, &processes);
        // A sessão dos sons do Windows não diz o processo: vem com zero.
        let is_system_active =
            sessions.iter().any(|session| session.process == 0 && session.is_active);
        let programs = sessions
            .iter()
            .filter(|session| session.process != 0 && session.process != own_id)
            .map(|session| (session.process, session.is_active))
            .chain(hosts.into_iter().map(|id| (id, is_system_active)))
            .filter_map(|(id, is_active)| Some(Program { process: processes.get(id)?, is_active }))
            .collect();
        Ok((programs, plan))
    }

    fn reconcile_captures(&mut self, plan: CapturePlan, now: Instant) {
        let gone: Vec<_> = self
            .captures
            .keys()
            .filter(|key| !plan.capture.iter().any(|process| process.key == **key))
            .copied()
            .collect();
        for key in gone {
            if let Some((_, stream)) = self.captures.remove(&key) {
                self.closing.extend(stream.close());
            }
        }
        for process in plan.capture {
            let key = process.key;
            let (process, stream) =
                self.captures.entry(key).or_insert_with(|| (process, ManagedStream::default()));
            stream.maintain(now, || {
                let name = system_sounds::source_name(&process.executable);
                let kind = SourceKind::Application(name.into());
                let feed = self.graph.add_source(&self.shared, &kind);
                Worker::spawn("telstar-capture", move |context| {
                    capture::run_process(key.id, feed, context)
                })
            });
        }
    }

    fn capture_note(&self, unavailable: &[ProcessInfo]) -> Option<String> {
        let failed = self
            .captures
            .values()
            .filter(|(_, stream)| stream.failure().is_some())
            .map(|(process, _)| process);
        let mut names: Vec<_> =
            unavailable.iter().chain(failed).map(|process| process.executable.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        (!names.is_empty()).then(|| format!("Sem captura: {}.", names.join(", ")))
    }

    fn publish_applications(&mut self, programs: Vec<Program>) {
        self.display_names.retain(|key, _| programs.iter().any(|it| it.process.key == *key));
        let mut applications = BTreeMap::new();
        for Program { process, is_active } in programs {
            let name = system_sounds::source_name(&process.executable);
            let display_name = self
                .display_names
                .entry(process.key)
                .or_insert_with(|| display_name(&process))
                .clone();
            let application = applications.entry(name.to_owned()).or_insert_with(|| {
                AudioApplication { executable: name.into(), display_name, active: false }
            });
            application.active |= is_active;
        }
        *self.shared.applications.lock().unwrap_or_else(PoisonError::into_inner) =
            applications.into_values().collect();
    }

    fn shut_down(mut self) {
        let captures = self.captures.into_values().map(|(_, stream)| stream);
        let slots = self.outputs.into_iter().chain([self.microphone]).map(|slot| slot.stream);
        self.closing.extend(slots.chain(captures).filter_map(ManagedStream::close));
        let deadline = Instant::now() + SHUTDOWN_LIMIT;
        for worker in self.closing {
            worker.join_until(deadline);
        }
    }
}

impl DeviceSlot {
    /// Troca o dispositivo. Devolve o fluxo anterior, já mandado parar.
    fn assign(&mut self, device: Option<&DeviceId>) -> Option<Worker> {
        if self.device.as_ref() == device {
            return None;
        }
        self.device = device.cloned();
        std::mem::take(&mut self.stream).close()
    }

    fn maintain(&mut self, now: Instant, open: impl FnOnce(DeviceId) -> Worker) {
        if let Some(device) = &self.device {
            self.stream.maintain(now, || open(device.clone()));
        }
    }

    fn role_state(&self) -> RoleState {
        match self.device {
            Some(_) => self.stream.role_state(),
            None => RoleState::Unassigned,
        }
    }
}
