//! Leva os fluxos abertos ao que o estado pede, a cada mudança no servidor de som.

use std::{
    cell::Ref,
    collections::{BTreeMap, HashMap},
    sync::Arc,
    time::{Duration, Instant},
};

use telstar_core::{AudioApplication, DeviceDirection, DeviceId, DeviceRole, Devices, CALLS};

use super::{
    microphone,
    stream::{Endpoint, Host, NodeStream},
    virtual_device::{ProgramSink, VirtualDevice},
    world::{ProgramStream, World},
};
use crate::{
    graph::Graph,
    managed_stream::{DeviceSlot, ManagedStream},
    routing::{Output, SourceKind},
    shared::Shared,
    status::{Pulse, RoleState},
    stream_error::StreamError,
};

/// Várias rodadas: uma volta lenta não pode parecer um dispositivo quebrado.
const SINK_MAX_SILENCE: Duration = Duration::from_secs(3);
/// Um programa que fecha e reabre o microfone em seguida não derruba a redução de ruído.
const UNHEARD_LIMIT: Duration = Duration::from_secs(10);

type Slot = DeviceSlot<Endpoint, NodeStream>;

/// Tudo aqui morre com a conexão; a mesa e os ajustes, não.
pub struct Supervisor<'a> {
    shared: &'a Arc<Shared>,
    graph: &'a mut Graph,
    host: Host,
    outputs: [Slot; 3],
    microphone: Slot,
    calls: Slot,
    program_sink: ProgramSink,
    sink_pulse: Arc<Pulse>,
    captures: HashMap<String, (String, ManagedStream<NodeStream>)>,
    /// Por onde o usuário já ouve.
    heard_on: Option<Endpoint>,
    heard_at: Instant,
}

impl<'a> Supervisor<'a> {
    pub fn new(shared: &'a Arc<Shared>, graph: &'a mut Graph, host: Host) -> Self {
        Self {
            shared,
            graph,
            host,
            outputs: Default::default(),
            microphone: Slot::default(),
            calls: Slot::default(),
            program_sink: ProgramSink::default(),
            sink_pulse: Arc::default(),
            captures: HashMap::new(),
            heard_on: None,
            heard_at: Instant::now(),
        }
    }

    pub fn reconcile(&mut self) {
        let devices = self.shared.routing.devices();
        let now = Instant::now();
        self.reconcile_outputs(&devices, now);
        self.reconcile_microphone(&devices, now);
        self.notice_listeners(&devices, now);
        self.reconcile_calls(&devices, now);
        self.reconcile_sink(&devices, now);
        for (lane, slot) in self.graph.lanes.iter_mut().zip(&self.outputs) {
            lane.collect_finished(slot.device.is_none());
        }
    }

    fn reconcile_outputs(&mut self, devices: &Devices, now: Instant) {
        for (index, output) in Output::ALL.into_iter().enumerate() {
            let role = output.role();
            let wanted = devices.get(role);
            let found = if wanted.is_some() && wanted == devices.sink.as_ref() {
                Some(Err(StreamError::loops_back()))
            } else {
                self.find(role, wanted, DeviceDirection::Output)
            };
            let (slot, lane) = (&mut self.outputs[index], &self.graph.lanes[index]);
            slot.assign(endpoint(&found));
            slot.maintain(now, |endpoint| {
                let mixer = lane.mixer.clone();
                if let Ok(mut mixer) = mixer.lock() {
                    mixer.restart();
                }
                let name = match output {
                    Output::Monitor => "monitor",
                    Output::Stream => "stream",
                    Output::VirtualMicrophone => "voice",
                };
                NodeStream::play(&self.host, name, &endpoint, move |block| {
                    // Só há disputa enquanto o fluxo anterior termina de soltar a mesa.
                    match mixer.try_lock() {
                        Ok(mut mixer) => mixer.render(block, Instant::now()),
                        Err(_) => block.fill(crate::frame::SILENCE),
                    }
                })
            });
            self.shared.status.set(role, state_of(slot, found));
            if output == Output::Monitor && slot.stream.has_played() && self.heard_on != slot.device
            {
                self.heard_on = slot.device.clone();
                if let Some(device) = wanted {
                    // Sem surround neste sistema, saber se é fone não muda nada.
                    self.shared.routing.start_monitor(device, false);
                }
            }
        }
    }

    fn reconcile_microphone(&mut self, devices: &Devices, now: Instant) {
        let role = DeviceRole::Microphone;
        let found = self.find(role, devices.microphone.as_ref(), DeviceDirection::Input);
        let slot = &mut self.microphone;
        slot.assign(endpoint(&found));
        slot.maintain(now, |endpoint| {
            let mut voice = microphone::treat(
                self.shared.microphone.clone(),
                self.shared.microphone_test.clone(),
                self.graph.add_source(self.shared, &SourceKind::Microphone),
                self.graph.add_source(self.shared, &SourceKind::MicrophoneTest),
            );
            let receive = move |frames: &[_]| voice.write(frames);
            NodeStream::record(&self.host, "input", &endpoint, receive)
        });
        self.shared.status.set(role, state_of(slot, found));
    }

    /// Sem ninguém ouvindo, o microfone passa para o modelo leve.
    fn notice_listeners(&mut self, devices: &Devices, now: Instant) {
        let world = self.world();
        // Num dispositivo de fora não dá para saber quem ouve do outro lado.
        let is_recorded = |device: &DeviceId| {
            VirtualDevice::from_id(device).is_none() || world.is_recorded(device)
        };
        let is_heard = self.shared.microphone_test.is_watched()
            || self.shared.routing.is_microphone_monitored()
            || [&devices.stream, &devices.virtual_microphone]
                .into_iter()
                .flatten()
                .any(is_recorded);
        drop(world);
        if is_heard {
            self.heard_at = now;
        }
        self.shared.microphone.set_heard(now.duration_since(self.heard_at) < UNHEARD_LIMIT);
    }

    fn reconcile_calls(&mut self, devices: &Devices, now: Instant) {
        let role = DeviceRole::Calls;
        let wanted = devices.calls.as_ref();
        // O motor toca nestes, e capturá-los de volta poria o som em círculo.
        let taken = [&devices.sink, &devices.monitor, &devices.stream, &devices.virtual_microphone];
        let found = if wanted.is_some() && taken.iter().any(|other| other.as_ref() == wanted) {
            Some(Err(StreamError::already_taken()))
        } else {
            self.find(role, wanted, DeviceDirection::Output)
        };
        let slot = &mut self.calls;
        slot.assign(endpoint(&found));
        slot.maintain(now, |endpoint| {
            let kind = SourceKind::Application(CALLS.into());
            let mut feed = self.graph.add_source(self.shared, &kind);
            let receive = move |frames: &[_]| feed.write(frames);
            match endpoint {
                Endpoint::Virtual(_) => NodeStream::record(&self.host, "calls", &endpoint, receive),
                Endpoint::Node { .. } => {
                    NodeStream::record_output(&self.host, "calls", &endpoint, receive)
                }
            }
        });
        self.shared.status.set(role, state_of(slot, found));
    }

    fn reconcile_sink(&mut self, devices: &Devices, now: Instant) {
        let role = DeviceRole::Sink;
        let wanted = devices.sink.as_ref();
        if wanted.map(String::as_str) == Some(VirtualDevice::Sink.id()) {
            let id = VirtualDevice::Sink.id();
            let exists = self.world().device(id, DeviceDirection::Output).is_some();
            self.program_sink.maintain(&self.host.core, exists, now);
        } else {
            let existing = self.world().id_of(VirtualDevice::Sink.id());
            self.program_sink.remove(&self.host.registry, existing);
        }
        let state = match (wanted, self.find(role, wanted, DeviceDirection::Output)) {
            (Some(sink), Some(Ok(_))) => {
                let exists = self.world().device(sink, DeviceDirection::Output).is_some();
                if exists {
                    self.sink_pulse.beat();
                }
                let programs = self.world().programs_on(sink);
                self.reconcile_captures(&programs, now);
                self.publish_applications(programs);
                RoleState::Open {
                    pulse: self.sink_pulse.clone(),
                    max_silence: SINK_MAX_SILENCE,
                    note: self.capture_note(),
                }
            }
            (_, found) => {
                self.captures.clear();
                self.publish_applications(Vec::new());
                found.and_then(Result::err).map_or(RoleState::Unassigned, RoleState::from)
            }
        };
        self.shared.status.set(role, state);
    }

    fn reconcile_captures(&mut self, programs: &[ProgramStream], now: Instant) {
        self.captures.retain(|serial, _| programs.iter().any(|stream| stream.serial == *serial));
        for ProgramStream { serial, program, .. } in programs {
            let (executable, stream) = self.captures.entry(serial.clone()).or_default();
            if *executable != program.executable {
                // O nome certo pode chegar depois do anúncio do fluxo.
                *executable = program.executable.clone();
                *stream = ManagedStream::default();
            }
            stream.maintain(now, || {
                let kind = SourceKind::Application(executable.clone());
                let mut feed = self.graph.add_source(self.shared, &kind);
                let endpoint = Endpoint::Node { name: executable.clone(), serial: serial.clone() };
                let receive = move |frames: &[_]| feed.write(frames);
                NodeStream::record(&self.host, "capture", &endpoint, receive)
            });
        }
    }

    fn capture_note(&self) -> Option<String> {
        let failed = self.captures.values().filter(|(_, stream)| stream.failure().is_some());
        let mut names: Vec<_> = failed.map(|(executable, _)| executable.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        (!names.is_empty()).then(|| format!("Sem captura: {}.", names.join(", ")))
    }

    fn publish_applications(&self, programs: Vec<ProgramStream>) {
        let mut applications = BTreeMap::new();
        for ProgramStream { program, is_active, .. } in programs {
            let application = applications.entry(program.executable.clone()).or_insert_with(|| {
                AudioApplication {
                    executable: program.executable,
                    display_name: program.display_name,
                    active: false,
                }
            });
            application.active |= is_active;
        }
        let calls = self.calls.device.as_ref().map(|device| {
            let name = match device {
                Endpoint::Virtual(device) => device.id(),
                Endpoint::Node { name, .. } => name,
            };
            AudioApplication {
                executable: CALLS.into(),
                display_name: "Chamadas".into(),
                active: self.world().programs_on(name).iter().any(|stream| stream.is_active),
            }
        });
        self.shared.publish_applications(applications.into_values().chain(calls).collect());
    }

    /// `None` se não há dispositivo escolhido.
    fn find(
        &self,
        role: DeviceRole,
        wanted: Option<&DeviceId>,
        direction: DeviceDirection,
    ) -> Option<Result<Endpoint, StreamError>> {
        let id = wanted?;
        Some(match VirtualDevice::from_id(id) {
            Some(device) if device.role() == role => Ok(Endpoint::Virtual(device)),
            Some(_) => Err(StreamError::already_taken()),
            None => self
                .world()
                .device(id, direction)
                .map(|node| Endpoint::Node { name: id.clone(), serial: node.serial().into() })
                .ok_or_else(StreamError::disconnected),
        })
    }

    fn world(&self) -> Ref<'_, World> {
        self.host.world.borrow()
    }
}

fn endpoint(found: &Option<Result<Endpoint, StreamError>>) -> Option<&Endpoint> {
    found.as_ref()?.as_ref().ok()
}

fn state_of(slot: &Slot, found: Option<Result<Endpoint, StreamError>>) -> RoleState {
    match found {
        Some(Err(error)) => error.into(),
        _ => slot.role_state(),
    }
}
