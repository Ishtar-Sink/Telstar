use ::wasapi::{Device, DeviceEnumerator, DeviceState, Direction, WasapiError};

use windows::{
    core::Interface,
    Win32::{
        Media::Audio::{Headphones, Headset, IMMDevice, PKEY_AudioEndpoint_FormFactor},
        System::Com::{StructuredStorage::PropVariantToUInt32, STGM_READ},
    },
};

use telstar_core::{AudioDevice, DeviceDirection, DeviceId, EngineError};

use super::{error::StreamError, worker::enter_com};

/// Lista os dispositivos ativos.
///
/// Roda numa linha própria porque quem chama pode já ter escolhido outro modo do COM, como faz a
/// linha principal de uma interface.
pub fn list() -> Result<Vec<AudioDevice>, EngineError> {
    std::thread::spawn(|| {
        enter_com()?;
        Ok(enumerate()?)
    })
    .join()
    .map_err(|_| EngineError("A listagem de dispositivos falhou.".into()))?
    .map_err(|StreamError(reason)| EngineError(reason))
}

pub fn open(id: &str) -> Result<Device, StreamError> {
    let device = DeviceEnumerator::new()?.get_device(id)?;
    match device.get_state()? {
        DeviceState::Active => Ok(device),
        _ => Err(StreamError::disconnected()),
    }
}

/// Saída em que o Windows toca os próprios sons. `None` se não há nenhuma.
pub fn default_output() -> Option<DeviceId> {
    DeviceEnumerator::new().ok()?.get_default_device(Direction::Render).ok()?.get_id().ok()
}

/// Dispositivos que gravam, físicos ou não. Quem chama já entrou no COM.
pub fn recording_ids() -> Result<Vec<DeviceId>, StreamError> {
    let devices = DeviceEnumerator::new()?.get_device_collection(Direction::Capture)?;
    let ids = (&devices).into_iter().filter_map(|device| device.ok()?.get_id().ok()).collect();
    Ok(ids)
}

fn enumerate() -> Result<Vec<AudioDevice>, WasapiError> {
    let enumerator = DeviceEnumerator::new()?;
    let mut devices = Vec::new();
    for (direction, kind) in
        [(Direction::Render, DeviceDirection::Output), (Direction::Capture, DeviceDirection::Input)]
    {
        for device in &enumerator.get_device_collection(direction)? {
            // Um dispositivo pode sumir no meio da listagem; os outros continuam valendo.
            if let Ok(device) = device.and_then(|device| describe(&device, kind)) {
                devices.push(device);
            }
        }
    }
    Ok(devices)
}

fn describe(device: &Device, direction: DeviceDirection) -> Result<AudioDevice, WasapiError> {
    Ok(AudioDevice {
        id: device.get_id()?,
        name: device.get_friendlyname()?,
        direction,
        headphones: has_headphone_form(device),
        channels: device.get_device_format().map_or(0, |format| format.get_nchannels()),
    })
}

/// O Windows informa a saída como fone ou headset. Quem chama já entrou no COM.
pub fn is_headphones(id: &str) -> bool {
    open(id).is_ok_and(|device| has_headphone_form(&device))
}

fn has_headphone_form(device: &Device) -> bool {
    let pointer = device.as_raw();
    // SAFETY: o ponteiro é o `IMMDevice` de `device`, emprestado durante esta função.
    let Some(device) = (unsafe { IMMDevice::from_raw_borrowed(&pointer) }) else { return false };
    // SAFETY: só leitura, com objetos COM válidos; o `PROPVARIANT` se libera sozinho.
    let form = unsafe {
        device
            .OpenPropertyStore(STGM_READ)
            .and_then(|properties| properties.GetValue(&PKEY_AudioEndpoint_FormFactor))
            .and_then(|value| PropVariantToUInt32(&value))
    };
    form.is_ok_and(|form| [Headphones.0, Headset.0].contains(&(form as i32)))
}
