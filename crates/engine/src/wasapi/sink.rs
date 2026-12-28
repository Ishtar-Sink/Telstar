use ::wasapi::{AudioSessionManager, Device, DeviceState, SessionState, WasapiError};

use telstar_core::DeviceId;

use super::{devices, error::StreamError};
use crate::capture_plan::ProcessId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Session {
    pub process: ProcessId,
    pub is_active: bool,
}

/// Lista quem tem sessão de som no cabo de entrada.
#[derive(Default)]
pub struct SinkWatcher {
    open: Option<OpenSink>,
}

struct OpenSink {
    id: DeviceId,
    device: Device,
    manager: AudioSessionManager,
}

impl SinkWatcher {
    pub fn sessions(&mut self, id: &DeviceId) -> Result<Vec<Session>, StreamError> {
        // Fica guardado só se funcionar: depois de um erro, a próxima consulta reabre do zero.
        let sink = match self.open.take() {
            Some(sink) if sink.id == *id => sink,
            _ => OpenSink::open(id)?,
        };
        let sessions = sink.sessions()?;
        self.open = Some(sink);
        Ok(sessions)
    }
}

impl OpenSink {
    fn open(id: &DeviceId) -> Result<Self, StreamError> {
        let device = devices::open(id)?;
        let manager = device.get_iaudiosessionmanager()?;
        Ok(Self { id: id.clone(), device, manager })
    }

    fn sessions(&self) -> Result<Vec<Session>, StreamError> {
        if self.device.get_state()? != DeviceState::Active {
            return Err(StreamError::disconnected());
        }
        let enumerator = self.manager.get_audiosessionenumerator()?;
        let sessions = (0..enumerator.get_count()?)
            // Uma sessão pode acabar no meio da listagem; as outras continuam valendo.
            .filter_map(|index| read_session(&enumerator.get_session(index).ok()?).ok().flatten())
            .collect();
        Ok(sessions)
    }
}

fn read_session(session: &::wasapi::AudioSessionControl) -> Result<Option<Session>, WasapiError> {
    let state = session.get_state()?;
    if state == SessionState::Expired {
        return Ok(None);
    }
    let process = session.get_process_id()?;
    Ok(Some(Session { process, is_active: state == SessionState::Active }))
}
