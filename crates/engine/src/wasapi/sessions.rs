use ::wasapi::{AudioSessionManager, Device, DeviceState, SessionState, WasapiError};

use telstar_core::DeviceId;

use super::{devices, error::StreamError};
use crate::capture_plan::ProcessId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Session {
    pub process: ProcessId,
    pub is_active: bool,
}

/// Lista quem tem sessão de som num dispositivo.
#[derive(Default)]
pub struct SessionWatcher {
    open: Option<OpenDevice>,
}

struct OpenDevice {
    id: DeviceId,
    device: Device,
    manager: AudioSessionManager,
}

impl SessionWatcher {
    pub fn sessions(&mut self, id: &DeviceId) -> Result<Vec<Session>, StreamError> {
        // Fica guardado só se funcionar: depois de um erro, a próxima consulta reabre do zero.
        let device = match self.open.take() {
            Some(open) if open.id == *id => open,
            _ => OpenDevice::open(id)?,
        };
        let sessions = device.sessions()?;
        self.open = Some(device);
        Ok(sessions)
    }

    /// Algum programa além do Telstar toca ou grava agora neste dispositivo.
    pub fn is_used_by_others(&mut self, id: &DeviceId) -> Result<bool, StreamError> {
        let own_id = std::process::id();
        let sessions = self.sessions(id)?;
        Ok(sessions.iter().any(|session| session.is_active && session.process != own_id))
    }
}

impl OpenDevice {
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
