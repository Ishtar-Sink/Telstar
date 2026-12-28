#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use guardian::ports::{
    AppProcess, AppStatus, AudioEndpoints, Output, OutputKind, PortError, PortResult, RecordStore,
    Role, SettingsSource, Volume,
};
use guardian::record::Record;
use guardian::settings::Settings;
use telstar_core::DeviceId;

pub const CABLE: &str = "cable";
pub const SPEAKERS: &str = "speakers";
pub const HEADSET: &str = "headset";
pub const TV: &str = "tv";
pub const SONAR: &str = "sonar";

/// Ganho 0,1 = -20 dB.
pub const SAFE: f32 = -20.0;
pub const NORMAL: f32 = -6.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Call {
    Save(Record),
    SetVolume(String, f32),
    SetDefault(String, Role),
    Start { hidden: bool },
    ShowRunning,
    Kill,
}

/// O PC de mentira. Sobrevive ao vigia, para simular quedas dele e de energia.
pub struct Pc {
    pub outputs: Vec<Output>,
    pub volumes: BTreeMap<String, f32>,
    pub step: f32,
    /// Dispositivos que não baixam além de 0 dB.
    pub shallow: Vec<String>,
    pub defaults: Vec<(Role, Option<String>)>,
    pub disk: Record,
    pub settings: Settings,
    pub app: AppStatus,
    pub calls: Vec<Call>,
    pub broken: Option<Break>,
}

/// Onde o PC de mentira falha.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Break {
    Disk,
    SetVolume,
    IgnoreVolume,
    SetDefault(Role),
}

#[derive(Clone)]
pub struct Shared(pub Rc<RefCell<Pc>>);

impl Shared {
    pub fn new() -> Self {
        let output = |id: &str, kind| Output { id: id.into(), kind };
        Self(Rc::new(RefCell::new(Pc {
            outputs: vec![
                output(SONAR, OutputKind::Virtual),
                output(CABLE, OutputKind::Virtual),
                output(TV, OutputKind::Display),
                output(HEADSET, OutputKind::Speakers),
                output(SPEAKERS, OutputKind::Speakers),
            ],
            volumes: [CABLE, SPEAKERS, HEADSET, TV, SONAR]
                .map(|id| (id.to_string(), NORMAL))
                .into(),
            step: 0.0,
            shallow: Vec::new(),
            defaults: Role::ALL.map(|role| (role, Some(SPEAKERS.into()))).into(),
            disk: Record::default(),
            settings: Settings {
                manage_default_device: true,
                sink: Some(CABLE.into()),
                monitor: Some(SPEAKERS.into()),
                other_cables: Vec::new(),
                fallback_gain: 0.1,
            },
            app: AppStatus::NotStarted,
            calls: Vec::new(),
            broken: None,
        })))
    }

    pub fn edit<T>(&self, change: impl FnOnce(&mut Pc) -> T) -> T {
        change(&mut self.0.borrow_mut())
    }

    pub fn volume_of(&self, id: &str) -> f32 {
        self.0.borrow().volumes[id]
    }

    pub fn default_for(&self, role: Role) -> String {
        self.edit(|pc| pc.default_slot(role).clone().unwrap_or_default())
    }

    pub fn defaults(&self) -> [String; 3] {
        Role::ALL.map(|role| self.default_for(role))
    }

    pub fn choose_default(&self, id: &str) {
        self.edit(|pc| {
            for role in Role::ALL {
                *pc.default_slot(role) = Some(id.into());
            }
        });
    }

    pub fn unplug(&self, id: &str) {
        self.edit(|pc| pc.outputs.retain(|output| output.id != id));
    }

    pub fn plug(&self, id: &str) {
        let output = Output { id: id.into(), kind: OutputKind::Speakers };
        self.edit(|pc| pc.outputs.push(output));
    }

    pub fn take_calls(&self) -> Vec<Call> {
        self.edit(|pc| std::mem::take(&mut pc.calls))
    }
}

impl Pc {
    fn default_slot(&mut self, role: Role) -> &mut Option<String> {
        let slot = self.defaults.iter_mut().find(|(slot, _)| *slot == role);
        &mut slot.unwrap().1
    }
}

fn failure<T>() -> PortResult<T> {
    Err(PortError("falha simulada".into()))
}

impl AudioEndpoints for Shared {
    fn active_outputs(&self) -> PortResult<Vec<Output>> {
        Ok(self.0.borrow().outputs.clone())
    }

    fn default_output(&self, role: Role) -> PortResult<Option<DeviceId>> {
        Ok(self.edit(|pc| pc.default_slot(role).clone()))
    }

    fn set_default_output(&mut self, id: &DeviceId, role: Role) -> PortResult<()> {
        self.edit(|pc| {
            if pc.broken == Some(Break::SetDefault(role)) {
                return failure();
            }
            let is_loud = pc.volumes[id] > SAFE + 0.01;
            let main = pc.default_slot(Role::Console).clone();
            // A regra que nunca pode falhar: som que estava no cabo não cai em caixas altas.
            assert!(
                id == CABLE || !is_loud || main.as_ref() == Some(id),
                "som direto em {id} a {} dB",
                pc.volumes[id]
            );
            *pc.default_slot(role) = Some(id.clone());
            pc.calls.push(Call::SetDefault(id.clone(), role));
            Ok(())
        })
    }

    fn volume(&self, id: &DeviceId) -> PortResult<Volume> {
        let pc = self.0.borrow();
        if !pc.outputs.iter().any(|output| output.id == *id) {
            return failure();
        }
        let min = if pc.shallow.contains(id) { 0.0 } else { -60.0 };
        Ok(Volume { current: pc.volumes[id], min, max: 0.0, step: pc.step })
    }

    fn set_volume(&mut self, id: &DeviceId, decibels: f32) -> PortResult<()> {
        self.edit(|pc| {
            match pc.broken {
                Some(Break::SetVolume) => return failure(),
                Some(Break::IgnoreVolume) => return Ok(()),
                _ => {}
            }
            let rounded =
                if pc.step > 0.0 { (decibels / pc.step).round() * pc.step } else { decibels };
            pc.volumes.insert(id.clone(), rounded);
            pc.calls.push(Call::SetVolume(id.clone(), decibels));
            Ok(())
        })
    }
}

impl RecordStore for Shared {
    fn load(&self) -> Record {
        self.0.borrow().disk.clone()
    }

    fn save(&self, record: &Record) -> PortResult<()> {
        self.edit(|pc| {
            if pc.broken == Some(Break::Disk) {
                return failure();
            }
            pc.disk = record.clone();
            pc.calls.push(Call::Save(record.clone()));
            Ok(())
        })
    }
}

impl SettingsSource for Shared {
    fn load(&mut self) -> Settings {
        self.0.borrow().settings.clone()
    }
}

impl AppProcess for Shared {
    fn start(&mut self, hidden: bool) -> PortResult<()> {
        self.edit(|pc| {
            pc.app = AppStatus::Running;
            pc.calls.push(Call::Start { hidden });
        });
        Ok(())
    }

    fn status(&mut self) -> AppStatus {
        self.0.borrow().app
    }

    fn kill(&mut self) -> PortResult<()> {
        self.edit(|pc| {
            pc.app = AppStatus::Exited(Some(1));
            pc.calls.push(Call::Kill);
        });
        Ok(())
    }

    fn show_running(&mut self) -> PortResult<()> {
        self.edit(|pc| pc.calls.push(Call::ShowRunning));
        Ok(())
    }
}
