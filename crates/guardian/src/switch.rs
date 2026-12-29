//! Troca a saída padrão entre o cabo e as caixas sem nunca soltar som a todo volume.

use std::time::Duration;

use telstar_core::DeviceId;

use crate::log;
use crate::ports::{
    AudioEndpoints, Output, OutputKind, PortError, PortResult, RecordStore, Role, Volume,
};
use crate::record::{Record, SavedVolume};
use crate::settings::{Handover, Settings};

/// Tempo para os programas migrarem para o cabo antes de as caixas voltarem ao volume normal.
const STREAMS_MOVE_TIME: Duration = Duration::from_millis(700);
/// Um dispositivo que acabou de voltar informa por instantes um volume que não é de ninguém.
const VOLUME_SETTLE_TIME: Duration = Duration::from_secs(3);
const TOLERANCE_DB: f32 = 0.5;
/// Um passo absurdo informado pelo driver não pode fazer toda mudança do usuário parecer nossa.
const MAX_TOLERANCE_DB: f32 = 3.0;

pub struct OutputSwitch<E, R> {
    endpoints: E,
    store: R,
    record: Record,
    /// Cópia do que está no disco, para não gravar à toa.
    stored: Record,
    /// A entrega já feita. Enquanto valer, uma saída escolhida pelo usuário é respeitada.
    engaged: Option<Handover>,
    moved_at: Option<Duration>,
    doubt: Option<Doubt>,
}

/// Um volume diferente do que o vigia deixou, que só depois de estável conta como do usuário.
struct Doubt {
    device: DeviceId,
    volume: f32,
    since: Duration,
}

impl<E: AudioEndpoints, R: RecordStore> OutputSwitch<E, R> {
    pub fn new(endpoints: E, store: R) -> Self {
        let record = store.load();
        let stored = record.clone();
        Self { endpoints, store, record, stored, engaged: None, moved_at: None, doubt: None }
    }

    /// Se algo ainda toca no cabo, leva para as caixas, antes baixando o volume delas. Pode ser
    /// repetido à vontade.
    pub fn to_speakers(&mut self, settings: &Settings) -> PortResult<()> {
        self.engaged = None;
        self.moved_at = None;
        let cables = self.cables(settings);
        let roles = self.roles_on(&cables)?;
        if !roles.is_empty() {
            let target = self.choose_speakers(settings, &cables)?;
            log::write(&format!("devolvendo o som para {target}"));
            // Se o usuário já ouve por ela, o volume é o que ele escolheu.
            if self.endpoints.default_output(Role::Console)?.as_ref() != Some(&target) {
                self.lower(&target, settings.fallback_gain)?;
            }
            for role in roles {
                self.endpoints.set_default_output(&target, role)?;
            }
            self.record.fallback = Some(target);
        }
        self.record.held_cables.clear();
        self.persist();
        Ok(())
    }

    /// Entrega a saída padrão ao cabo, uma vez, e depois devolve às caixas o volume delas.
    pub fn to_cable(&mut self, settings: &Settings, now: Duration) -> PortResult<()> {
        let Some(handover) = settings.handover() else {
            self.record.accepted_sink = None;
            if !self.record.held_cables.is_empty() {
                return self.to_speakers(settings);
            }
            self.engaged = None;
            self.persist();
            return self.restore_volumes(now);
        };
        if self.engaged.as_ref() != Some(&handover) {
            self.engage(handover, now)?;
        }
        self.restore_volumes(now)
    }

    fn engage(&mut self, handover: Handover, now: Duration) -> PortResult<()> {
        let Some(current) = self.endpoints.default_output(Role::Console)? else {
            return Ok(());
        };
        let sink = &handover.sink;
        let on_cable = current == *sink || self.record.held_cables.contains(&current);
        // Ligar a troca autoriza sair de qualquer saída, como a de outro mixer.
        let is_first_time = self.record.accepted_sink.as_ref() != Some(sink);
        let is_ours = on_cable
            || is_first_time
            || current == handover.monitor
            || self.record.fallback.as_ref() == Some(&current);
        if !is_ours {
            log::write(&format!("o usuário escolheu outra saída, {current}; nada a trocar"));
            return Ok(());
        }
        if !self.endpoints.active_outputs()?.iter().any(|output| output.id == *sink) {
            return Err(PortError(format!("o cabo {sink} não está ativo")));
        }

        if !on_cable {
            self.record.previous_default = Some(current);
        }
        if !self.record.held_cables.contains(sink) {
            self.record.held_cables.push(sink.clone());
        }
        // Antes de trocar: se a energia cair agora, a próxima partida sabe desfazer.
        self.persist();
        for role in Role::ALL {
            if self.endpoints.default_output(role)?.as_ref() != Some(sink) {
                self.endpoints.set_default_output(sink, role)?;
            }
        }
        log::write(&format!("som entregue ao cabo {sink}"));
        self.record.held_cables.retain(|cable| cable == sink);
        self.record.fallback = None;
        self.record.accepted_sink = Some(sink.clone());
        self.persist();
        self.engaged = Some(handover);
        self.moved_at = Some(now);
        Ok(())
    }

    fn restore_volumes(&mut self, now: Duration) -> PortResult<()> {
        let is_moving =
            self.moved_at.is_some_and(|moved| now.saturating_sub(moved) < STREAMS_MOVE_TIME);
        if self.record.volumes.is_empty() || is_moving {
            return Ok(());
        }
        let in_use = self.default_outputs()?;
        let active = self.endpoints.active_outputs()?;
        for saved in self.record.volumes.clone() {
            // Com som direto ou desconectado, o volume fica guardado para depois.
            let can_restore = !in_use.contains(&saved.device)
                && active.iter().any(|output| output.id == saved.device);
            if can_restore && self.restore(&saved, now)? {
                self.record.volumes.retain(|other| other.device != saved.device);
                self.persist();
            }
        }
        Ok(())
    }

    /// Devolve `false` enquanto não dá para saber de quem é o volume atual.
    fn restore(&mut self, saved: &SavedVolume, now: Duration) -> PortResult<bool> {
        let volume = self.endpoints.volume(&saved.device)?;
        if !saved.is_ours(volume.current, tolerance(&volume)) {
            if !self.is_settled(&saved.device, volume.current, now) {
                return Ok(false);
            }
            self.doubt = None;
            log::write(&format!("o usuário mudou o volume de {}; mantido", saved.device));
            return Ok(true);
        }
        self.doubt = None;
        log::write(&format!("volume de {} de volta a {} dB", saved.device, saved.original));
        let original = saved.original.min(volume.max).max(volume.min);
        self.endpoints.set_volume(&saved.device, original).map(|()| true)
    }

    fn is_settled(&mut self, device: &DeviceId, volume: f32, now: Duration) -> bool {
        match &self.doubt {
            Some(doubt) if doubt.device == *device && doubt.volume == volume => {
                now.saturating_sub(doubt.since) >= VOLUME_SETTLE_TIME
            }
            _ => {
                self.doubt = Some(Doubt { device: device.clone(), volume, since: now });
                false
            }
        }
    }

    /// Só retorna `Ok` com o dispositivo num volume seguro.
    fn lower(&mut self, device: &DeviceId, gain: f32) -> PortResult<()> {
        let volume = self.endpoints.volume(device)?;
        let tolerance = tolerance(&volume);
        let is_doubtful = self.doubt.take().is_some_and(|doubt| doubt.device == *device);
        let position = self.record.volumes.iter().position(|saved| {
            saved.device == *device && (is_doubtful || saved.is_ours(volume.current, tolerance))
        });
        if position.is_none() {
            // O usuário mexeu depois de nós: o original passa a ser o que ele deixou.
            self.record.volumes.retain(|saved| saved.device != *device);
        }
        let goal = safe_level(gain, &volume);
        if goal >= volume.current {
            return Ok(());
        }
        let position = position.unwrap_or_else(|| {
            self.record.volumes.push(SavedVolume {
                device: device.clone(),
                original: volume.current,
                applied: Vec::new(),
            });
            self.record.volumes.len() - 1
        });
        self.record.volumes[position].applied.push(goal);
        // Gravado antes de baixar: uma queda no meio não perde o volume original.
        self.persist();
        self.endpoints.set_volume(device, goal)?;

        let actual = self.endpoints.volume(device)?.current;
        if actual > goal + tolerance {
            return Err(PortError(format!("{device} não aceitou baixar o volume")));
        }
        if actual != goal {
            self.record.volumes[position].applied.push(actual);
        }
        Ok(())
    }

    fn choose_speakers(&self, settings: &Settings, cables: &[DeviceId]) -> PortResult<DeviceId> {
        let mut outputs = self.endpoints.active_outputs()?;
        outputs.retain(|output| {
            !cables.contains(&output.id)
                && !settings.other_cables.contains(&output.id)
                && settings.sink.as_ref() != Some(&output.id)
        });
        if let Some(monitor) = &settings.monitor {
            if outputs.iter().any(|output| output.id == *monitor) {
                return Ok(monitor.clone());
            }
        }
        let previous = self.record.previous_default.as_ref();
        outputs
            .into_iter()
            .filter(|output| output.kind != OutputKind::Virtual)
            .min_by_key(|Output { id, kind }| {
                (previous != Some(id), *kind, !self.can_be_safe(id, settings.fallback_gain))
            })
            .map(|output| output.id)
            .ok_or_else(|| PortError("nenhuma saída física ativa".into()))
    }

    /// Alguns dispositivos, como a saída de fone de certos microfones, só baixam uns poucos dB.
    fn can_be_safe(&self, device: &DeviceId, gain: f32) -> bool {
        self.endpoints
            .volume(device)
            .is_ok_and(|volume| gain <= 0.0 || volume.min <= decibels(gain))
    }

    /// Os cabos que cabe ao vigia esvaziar: os que ele mesmo escolheu e, com a troca autorizada,
    /// o configurado.
    fn cables(&self, settings: &Settings) -> Vec<DeviceId> {
        let configured = settings.handover().map(|handover| handover.sink);
        self.record.held_cables.iter().cloned().chain(configured).collect()
    }

    fn roles_on(&self, cables: &[DeviceId]) -> PortResult<Vec<Role>> {
        let mut roles = Vec::new();
        for role in Role::ALL {
            if self.endpoints.default_output(role)?.is_some_and(|id| cables.contains(&id)) {
                roles.push(role);
            }
        }
        Ok(roles)
    }

    fn default_outputs(&self) -> PortResult<Vec<DeviceId>> {
        let outputs: PortResult<Vec<_>> =
            Role::ALL.iter().map(|&role| self.endpoints.default_output(role)).collect();
        Ok(outputs?.into_iter().flatten().collect())
    }

    /// Sem disco, o vigia segue com o que tem na memória: devolver o som importa mais.
    fn persist(&mut self) {
        if self.record == self.stored {
            return;
        }
        match self.store.save(&self.record) {
            Ok(()) => self.stored = self.record.clone(),
            Err(error) => log::write(&error.to_string()),
        }
    }
}

fn safe_level(gain: f32, volume: &Volume) -> f32 {
    let level = if gain > 0.0 { decibels(gain) } else { volume.min };
    level.min(volume.max).max(volume.min).min(volume.current)
}

fn decibels(gain: f32) -> f32 {
    20.0 * gain.log10()
}

fn tolerance(volume: &Volume) -> f32 {
    volume.step.clamp(TOLERANCE_DB, MAX_TOLERANCE_DB)
}
