//! Conexão com o servidor de som, refeita sempre que ele cai.

use std::{
    cell::Cell,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use ::pipewire::{
    channel::Receiver,
    context::ContextRc,
    core::{Listener, PW_ID_CORE},
    keys::CONFIG_NAME,
    loop_::Timeout,
    main_loop::MainLoopRc,
    properties::properties,
    Error,
};
use telstar_core::DeviceRole;

use super::{
    registry::{Changed, Registry},
    stream::Host,
    supervisor::Supervisor,
    virtual_device::VirtualDevice,
    DeviceList, Message,
};
use crate::{backoff::Backoff, graph::Graph, shared::Shared, status::RoleState};

const INTERVAL: Duration = Duration::from_millis(500);
/// `EPIPE` do Linux: o servidor fechou a conexão.
const BROKEN_PIPE: i32 = 32;
/// O servidor responde aos pedidos em ordem: na primeira volta chegam os objetos; na segunda, os
/// detalhes deles.
const LISTING_ROUNDS: u32 = 2;

pub fn run(shared: &Arc<Shared>, devices: &DeviceList, inbox: Receiver<Message>) {
    ::pipewire::init();
    let main_loop = match MainLoopRc::new(None) {
        Ok(main_loop) => main_loop,
        Err(error) => {
            tracing::error!(%error, "o motor de áudio não iniciou");
            return announce_loss(shared, devices);
        }
    };
    let (should_stop, changed) = (Rc::new(Cell::new(false)), Changed::default());
    let _inbox = inbox.attach(main_loop.loop_(), {
        let (should_stop, changed) = (should_stop.clone(), changed.clone());
        move |message| match message {
            Message::Sync => changed.set(true),
            Message::Stop => should_stop.set(true),
        }
    });
    let mut graph = Graph::new(shared);
    let mut backoff = Backoff::default();
    while !should_stop.get() {
        if backoff.is_ready(Instant::now()) {
            match Connection::open(&main_loop, &changed) {
                Ok(connection) => {
                    backoff.reset();
                    let keep_going = || !should_stop.get();
                    connection.serve(&main_loop, shared, devices, &mut graph, keep_going);
                }
                Err(error) => tracing::debug!(%error, "servidor de som fora do ar"),
            }
            backoff.record_failure(Instant::now());
            announce_loss(shared, devices);
        }
        graph.collect_finished();
        main_loop.loop_().iterate(Timeout::Finite(INTERVAL / 5));
    }
}

fn announce_loss(shared: &Shared, devices: &DeviceList) {
    devices.publish(None);
    shared.publish_applications(Vec::new());
    let wanted = shared.routing.devices();
    for role in [DeviceRole::Microphone, DeviceRole::Sink, DeviceRole::Monitor, DeviceRole::Stream]
        .into_iter()
        .chain([DeviceRole::VirtualMicrophone, DeviceRole::Calls])
    {
        let state = match wanted.get(role) {
            Some(_) => RoleState::Failed("O PipeWire não está respondendo.".into()),
            None => RoleState::Unassigned,
        };
        shared.status.set(role, state);
    }
}

struct Connection {
    is_lost: Rc<Cell<bool>>,
    /// Voltas de listagem já respondidas.
    rounds: Rc<Cell<u32>>,
    // Soltos nesta ordem.
    _registry: Registry,
    _listener: Listener,
    host: Host,
}

impl Connection {
    fn open(main_loop: &MainLoopRc, changed: &Changed) -> Result<Self, Error> {
        // O padrão, `client.conf`, deixa a linha de áudio sem prioridade de tempo real.
        let properties = properties! { *CONFIG_NAME => "client-rt.conf" };
        let core = ContextRc::new(main_loop, Some(properties))?.connect_rc(None)?;
        let is_lost = Rc::new(Cell::new(false));
        let rounds = Rc::new(Cell::new(0));
        let listener = core
            .add_listener_local()
            .done({
                let rounds = rounds.clone();
                move |_, _| rounds.set(rounds.get() + 1)
            })
            .error({
                let is_lost = is_lost.clone();
                move |id, _, code, message| {
                    // Erros dos fluxos chegam também por eles; os da conexão, só por aqui.
                    if id == PW_ID_CORE && code == -BROKEN_PIPE {
                        is_lost.set(true);
                    }
                    tracing::warn!(id, code, message, "erro do PipeWire");
                }
            })
            .register();
        let registry = core.get_registry_rc()?;
        let host = Host {
            core,
            registry: registry.clone(),
            world: Rc::default(),
            changed: changed.clone(),
        };
        let registry = Registry::watch(registry, &host.world, changed);
        Ok(Self { is_lost, rounds, _registry: registry, _listener: listener, host })
    }

    /// Volta quando o servidor cai ou `keep_going` diz não.
    fn serve(
        self,
        main_loop: &MainLoopRc,
        shared: &Arc<Shared>,
        devices: &DeviceList,
        graph: &mut Graph,
        keep_going: impl Fn() -> bool,
    ) {
        for round in 0..LISTING_ROUNDS {
            if self.host.core.sync(0).is_err() {
                return;
            }
            while self.rounds.get() <= round && !self.is_lost.get() && keep_going() {
                main_loop.loop_().iterate(Timeout::Finite(INTERVAL));
            }
        }
        let mut supervisor = Supervisor::new(shared, graph, self.host.clone());
        let mut reviewed_at = None;
        while !self.is_lost.get() && keep_going() {
            let is_due = reviewed_at.is_none_or(|at: Instant| at.elapsed() >= INTERVAL);
            if self.host.changed.replace(false) || is_due {
                supervisor.reconcile();
                let found = self.host.world.borrow().devices();
                devices.publish(Some(VirtualDevice::list().chain(found).collect()));
                reviewed_at = Some(Instant::now());
            }
            main_loop.loop_().iterate(Timeout::Finite(INTERVAL));
        }
    }
}
