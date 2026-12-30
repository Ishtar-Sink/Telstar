use telstar_core::DeviceId;
use thiserror::Error;

use crate::record::Record;
use crate::settings::Settings;

#[derive(Debug, Error, PartialEq)]
#[error("{0}")]
pub struct PortError(pub String);

pub type PortResult<T> = Result<T, PortError>;

/// Os três papéis em que o Windows guarda uma saída padrão. O Linux tem uma só para todos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    /// O que o usuário troca na barra de tarefas; vale como "a" saída padrão.
    Console,
    Multimedia,
    Communications,
}

impl Role {
    pub const ALL: [Role; 3] = [Role::Console, Role::Multimedia, Role::Communications];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OutputKind {
    /// Caixas, fone ou headset.
    Speakers,
    OtherPhysical,
    /// Monitor ou TV: muitas vezes sem caixa nenhuma ligada.
    Display,
    /// Cabo virtual: o som não chega a lugar nenhum.
    Virtual,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    pub id: DeviceId,
    pub kind: OutputKind,
}

/// Volume de um dispositivo, em dB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volume {
    pub current: f32,
    pub min: f32,
    pub max: f32,
    /// Passo do dispositivo: ele arredonda o que recebe.
    pub step: f32,
}

pub trait AudioEndpoints {
    fn active_outputs(&self) -> PortResult<Vec<Output>>;
    fn default_output(&self, role: Role) -> PortResult<Option<DeviceId>>;
    fn set_default_output(&mut self, id: &DeviceId, role: Role) -> PortResult<()>;
    fn volume(&self, id: &DeviceId) -> PortResult<Volume>;
    fn set_volume(&mut self, id: &DeviceId, decibels: f32) -> PortResult<()>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppStatus {
    NotStarted,
    Running,
    /// Sem código quando o sistema não o informa.
    Exited(Option<i32>),
}

pub trait AppProcess {
    fn start(&mut self, hidden: bool) -> PortResult<()>;
    fn status(&mut self) -> AppStatus;
    /// Encerra só o processo que `start` abriu.
    fn kill(&mut self) -> PortResult<()>;
    /// Pede a um app que já estava aberto para mostrar a janela.
    fn show_running(&mut self) -> PortResult<()>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Health {
    /// Responde e o som chega às caixas.
    Audible,
    /// Responde, mas sem som: dispositivo desconectado, por exemplo.
    Silent,
    Unreachable,
}

pub trait HealthProbe {
    fn check(&self) -> Health;
}

pub trait SettingsSource {
    /// Lê de novo a cada chamada: o app pode ter mudado o arquivo.
    fn load(&mut self) -> Settings;
}

pub trait RecordStore {
    fn load(&self) -> Record;
    fn save(&self, record: &Record) -> PortResult<()>;
}
