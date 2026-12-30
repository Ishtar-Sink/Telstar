//! Fluxos de som abertos no servidor. O som passa na linha de tempo real do PipeWire.

use std::{
    any::Any,
    cell::{Cell, RefCell},
    io::Cursor,
    panic::{catch_unwind, AssertUnwindSafe},
    rc::Rc,
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        Arc,
    },
    time::{Duration, Instant},
};

use ::pipewire::{
    core::CoreRc,
    properties::{properties, PropertiesBox},
    registry::RegistryRc,
    spa::{
        param::audio::{AudioFormat, AudioInfoRaw, MAX_CHANNELS},
        pod::{serialize::PodSerializer, Object, Pod, Value},
        sys,
        utils::Direction,
    },
    stream::{Stream, StreamFlags, StreamRc, StreamState},
    Error,
};

use super::{registry::Changed, virtual_device::VirtualDevice, world::World};
use crate::{
    frame::{sanitize, Frame, SAMPLE_RATE, SILENCE},
    managed_stream::AudioStream,
    status::Pulse,
    stream_error::StreamError,
};

/// Pedido ao servidor. Ele usa o menor entre os programas ligados ao mesmo dispositivo.
const LATENCY: &str = "480/48000";
/// Mais que as pausas do gerente de sessão, que para enquanto grava os ajustes dele no disco.
const LINK_LIMIT: Duration = Duration::from_secs(3);
const STRIDE: usize = size_of::<Frame>();
const COPY_BLOCK: usize = 256;

/// Do outro lado do fluxo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Endpoint {
    /// O fluxo é o próprio dispositivo, e os outros programas se ligam a ele.
    Virtual(VirtualDevice),
    /// Um nó que já existe. O número muda quando o dispositivo sai e volta.
    Node { name: String, serial: String },
}

/// O servidor em que os fluxos se abrem.
#[derive(Clone)]
pub struct Host {
    pub core: CoreRc,
    pub registry: RegistryRc,
    pub world: Rc<RefCell<World>>,
    pub changed: Changed,
}

pub struct NodeStream {
    /// `None` se quem se liga ao fluxo são os outros.
    world: Option<Rc<RefCell<World>>>,
    linked_at: Cell<Instant>,
    /// Solto antes do fluxo.
    listeners: Vec<Box<dyn Any>>,
    stream: Option<StreamRc>,
    pulse: Arc<Pulse>,
    failure: Rc<RefCell<Option<StreamError>>>,
    has_crashed: Arc<AtomicBool>,
}

impl NodeStream {
    /// Toca em `endpoint` o que `render` escrever. Quem define o tamanho do bloco é o servidor.
    pub fn play(
        host: &Host,
        name: &str,
        endpoint: &Endpoint,
        mut render: impl FnMut(&mut [Frame]) + Send + 'static,
    ) -> Self {
        let properties = describe(name, endpoint, "Playback");
        Self::open(host, properties, endpoint, Direction::Output, move |stream| {
            let Some(mut buffer) = stream.dequeue_buffer() else { return };
            let requested = buffer.requested() as usize;
            let Some(data) = buffer.datas_mut().first_mut() else { return };
            let count = data.data().and_then(frames_of).map_or(0, |frames| {
                let count = if requested == 0 { frames.len() } else { requested.min(frames.len()) };
                render(&mut frames[..count]);
                count
            });
            let chunk = data.chunk_mut();
            *chunk.offset_mut() = 0;
            *chunk.stride_mut() = STRIDE as i32;
            *chunk.size_mut() = (count * STRIDE) as u32;
        })
    }

    /// Entrega a `receive` o que toca em `endpoint`.
    pub fn record(
        host: &Host,
        name: &str,
        endpoint: &Endpoint,
        receive: impl FnMut(&[Frame]) + Send + 'static,
    ) -> Self {
        Self::record_with(host, describe(name, endpoint, "Capture"), endpoint, receive)
    }

    /// Entrega o que os outros programas tocam numa saída.
    pub fn record_output(
        host: &Host,
        name: &str,
        endpoint: &Endpoint,
        receive: impl FnMut(&[Frame]) + Send + 'static,
    ) -> Self {
        let mut properties = describe(name, endpoint, "Capture");
        properties.insert("stream.capture.sink", "true");
        Self::record_with(host, properties, endpoint, receive)
    }

    fn record_with(
        host: &Host,
        properties: PropertiesBox,
        endpoint: &Endpoint,
        mut receive: impl FnMut(&[Frame]) + Send + 'static,
    ) -> Self {
        Self::open(host, properties, endpoint, Direction::Input, move |stream| {
            let Some(mut buffer) = stream.dequeue_buffer() else { return };
            let Some(data) = buffer.datas_mut().first_mut() else { return };
            let (offset, size) = (data.chunk().offset() as usize, data.chunk().size() as usize);
            let Some(frames) = data
                .data()
                .and_then(|bytes| bytes.get_mut(offset..offset + size))
                .and_then(frames_of)
            else {
                return;
            };
            // A memória é do servidor e pode ser só de leitura.
            let mut clean = [SILENCE; COPY_BLOCK];
            for part in frames.chunks(COPY_BLOCK) {
                let clean = &mut clean[..part.len()];
                for (clean, frame) in clean.iter_mut().zip(part) {
                    *clean = frame.map(sanitize);
                }
                receive(clean);
            }
        })
    }

    fn open(
        host: &Host,
        properties: PropertiesBox,
        endpoint: &Endpoint,
        direction: Direction,
        process: impl FnMut(&Stream) + Send + 'static,
    ) -> Self {
        let mut opened = Self {
            world: matches!(endpoint, Endpoint::Node { .. }).then(|| host.world.clone()),
            linked_at: Cell::new(Instant::now()),
            listeners: Vec::new(),
            stream: None,
            pulse: Arc::default(),
            failure: Rc::default(),
            has_crashed: Arc::default(),
        };
        if let Err(error) = opened.connect(host, properties, endpoint, direction, process) {
            let reason = format!("O PipeWire recusou o fluxo de som: {error}");
            *opened.failure.borrow_mut() = Some(StreamError(reason));
        }
        opened
    }

    fn connect(
        &mut self,
        host: &Host,
        properties: PropertiesBox,
        endpoint: &Endpoint,
        direction: Direction,
        process: impl FnMut(&Stream) + Send + 'static,
    ) -> Result<(), Error> {
        let stream = StreamRc::new(host.core.clone(), "Telstar", properties)?;
        let (failure, changed) = (self.failure.clone(), host.changed.clone());
        let states = stream
            .add_local_listener::<()>()
            .state_changed(move |_, (), _, state| {
                let error = match state {
                    StreamState::Error(reason) => {
                        Some(StreamError(format!("O PipeWire fechou o fluxo de som: {reason}")))
                    }
                    StreamState::Unconnected => Some(StreamError::disconnected()),
                    _ => None,
                };
                if error.is_some() {
                    *failure.borrow_mut() = error;
                }
                changed.set(true);
            })
            .register()?;
        // Num ouvinte à parte: este roda em outra linha, e os dados dele não podem ser divididos.
        let (pulse, has_crashed) = (self.pulse.clone(), self.has_crashed.clone());
        let sounds = stream
            .add_local_listener_with_user_data(process)
            .process(move |stream, process| {
                if has_crashed.load(Relaxed) {
                    return;
                }
                // Um pânico não pode atravessar o código em C de quem chama.
                match catch_unwind(AssertUnwindSafe(|| process(stream))) {
                    Ok(()) => pulse.beat(),
                    Err(_) => has_crashed.store(true, Relaxed),
                }
            })
            .register()?;
        self.listeners = vec![Box::new(sounds), Box::new(states)];
        let mut flags = StreamFlags::MAP_BUFFERS | StreamFlags::RT_PROCESS;
        if matches!(endpoint, Endpoint::Node { .. }) {
            // Sem o dispositivo escolhido, melhor o silêncio que tocar em outro.
            flags |= StreamFlags::AUTOCONNECT | StreamFlags::DONT_RECONNECT;
        }
        let format = stereo_format();
        let format = Pod::from_bytes(&format).ok_or(Error::CreationFailed)?;
        stream.connect(direction, None, flags, &mut [format])?;
        self.stream = Some(stream);
        Ok(())
    }
}

impl NodeStream {
    /// Quem liga o fluxo ao dispositivo é o gerente de sessão. Ele pode reiniciar no meio do
    /// caminho e não ligar um fluxo que já existia.
    fn is_forgotten(&self) -> bool {
        let (Some(world), Some(stream)) = (&self.world, &self.stream) else { return false };
        if world.borrow().has_link(stream.node_id()) {
            self.linked_at.set(Instant::now());
        }
        self.linked_at.get().elapsed() > LINK_LIMIT
    }
}

impl AudioStream for NodeStream {
    fn is_finished(&self) -> bool {
        self.failure().is_some()
    }

    fn pulse(&self) -> Arc<Pulse> {
        self.pulse.clone()
    }

    fn failure(&self) -> Option<StreamError> {
        if self.has_crashed.load(Relaxed) {
            return Some(StreamError("Erro interno na linha de áudio.".into()));
        }
        self.failure.borrow().clone().or_else(|| self.is_forgotten().then(StreamError::stalled))
    }

    fn request_stop(&self) {
        if let Some(stream) = &self.stream {
            // Só volta depois que a linha de tempo real largou o fluxo.
            let _ = stream.disconnect();
        }
    }
}

impl Drop for NodeStream {
    fn drop(&mut self) {
        // Os dados da linha de tempo real são soltos com os ouvintes, então ela precisa ter parado.
        self.request_stop();
        self.listeners.clear();
    }
}

fn describe(name: &str, endpoint: &Endpoint, category: &str) -> PropertiesBox {
    let mut properties = properties! {
        "media.type" => "Audio",
        "media.category" => category,
        "application.name" => "Telstar",
        "node.latency" => LATENCY,
    };
    match endpoint {
        Endpoint::Virtual(device) => {
            properties.insert("node.name", device.id());
            properties.insert("node.description", device.name());
            properties.insert("media.class", device.media_class());
            properties.insert("node.virtual", "true");
            // Funciona mesmo sem ninguém ligado, para as barras de nível seguirem vivas.
            properties.insert("node.always-process", "true");
        }
        Endpoint::Node { serial, .. } => {
            properties.insert("node.name", format!("telstar.{name}"));
            properties.insert("target.object", serial.as_str());
        }
    }
    properties
}

fn frames_of(bytes: &mut [u8]) -> Option<&mut [Frame]> {
    let whole = bytes.len() - bytes.len() % STRIDE;
    bytemuck::try_cast_slice_mut(&mut bytes[..whole]).ok()
}

/// O formato interno do motor; o servidor converte o resto.
fn stereo_format() -> Vec<u8> {
    let mut info = AudioInfoRaw::new();
    info.set_format(AudioFormat::F32LE);
    info.set_rate(SAMPLE_RATE as u32);
    info.set_channels(2);
    let mut position = [0; MAX_CHANNELS];
    position[..2].copy_from_slice(&[sys::SPA_AUDIO_CHANNEL_FL, sys::SPA_AUDIO_CHANNEL_FR]);
    info.set_position(position);
    let format = Value::Object(Object {
        type_: sys::SPA_TYPE_OBJECT_Format,
        id: sys::SPA_PARAM_EnumFormat,
        properties: info.into(),
    });
    PodSerializer::serialize(Cursor::new(Vec::new()), &format)
        .map(|(cursor, _)| cursor.into_inner())
        .unwrap_or_default()
}
