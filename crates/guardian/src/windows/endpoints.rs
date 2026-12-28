use std::marker::PhantomData;

use telstar_core::DeviceId;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_EnumeratorName;
use windows::Win32::Foundation::{ERROR_NOT_FOUND, PROPERTYKEY};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    eCommunications, eConsole, eMultimedia, eRender, DigitalAudioDisplayDevice, EndpointFormFactor,
    Headphones, Headset, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator,
    PKEY_AudioEndpoint_FormFactor, Speakers, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::StructuredStorage::{
    PropVariantToStringAlloc, PropVariantToUInt32, PROPVARIANT,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    COINIT_MULTITHREADED, STGM_READ,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows_core::{Error, Result, HSTRING, PWSTR};

use super::policy_config::PolicyConfig;
use crate::ports::{AudioEndpoints, Output, OutputKind, PortError, PortResult, Role, Volume};

/// Mantém o COM iniciado na thread que o criou.
pub struct ComGuard(PhantomData<*const ()>);

impl ComGuard {
    pub fn new() -> PortResult<Self> {
        // SAFETY: sem pré-condições; o par `CoUninitialize` fica no `Drop`, na mesma thread, já
        // que o ponteiro no `PhantomData` impede enviar o guarda para outra.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok()?;
        Ok(Self(PhantomData))
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        // SAFETY: desfaz o `CoInitializeEx` bem-sucedido de `new`.
        unsafe { CoUninitialize() };
    }
}

impl From<Error> for PortError {
    fn from(error: Error) -> Self {
        Self(error.to_string())
    }
}

/// Os objetos COM são criados a cada chamada: assim o vigia sobrevive a um reinício do serviço de
/// áudio do Windows. Exige um [`ComGuard`] na thread.
pub struct CoreAudio;

impl AudioEndpoints for CoreAudio {
    fn active_outputs(&self) -> PortResult<Vec<Output>> {
        // SAFETY: só leitura, com objetos COM válidos e índices abaixo de `GetCount`.
        unsafe {
            let devices = enumerator()?.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
            (0..devices.GetCount()?)
                .map(|index| {
                    let device = devices.Item(index)?;
                    Ok(Output { id: device_id(&device)?, kind: kind(&device) })
                })
                .collect()
        }
    }

    fn default_output(&self, role: Role) -> PortResult<Option<DeviceId>> {
        // SAFETY: só leitura, com um objeto COM válido.
        match unsafe { enumerator()?.GetDefaultAudioEndpoint(eRender, windows_role(role)) } {
            Ok(device) => Ok(Some(device_id(&device)?)),
            Err(error) if error.code() == ERROR_NOT_FOUND.to_hresult() => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    fn set_default_output(&mut self, id: &DeviceId, role: Role) -> PortResult<()> {
        Ok(PolicyConfig::new()?.set_default(id, windows_role(role))?)
    }

    fn volume(&self, id: &DeviceId) -> PortResult<Volume> {
        let endpoint = endpoint_volume(id)?;
        let mut volume = Volume { current: 0.0, min: 0.0, max: 0.0, step: 0.0 };
        // SAFETY: os três ponteiros são campos distintos de `volume`, vivos durante a chamada.
        unsafe {
            endpoint.GetVolumeRange(&mut volume.min, &mut volume.max, &mut volume.step)?;
            volume.current = endpoint.GetMasterVolumeLevel()?;
        }
        Ok(volume)
    }

    fn set_volume(&mut self, id: &DeviceId, decibels: f32) -> PortResult<()> {
        // SAFETY: objeto COM válido; o contexto do evento é opcional e pode ser nulo.
        unsafe { endpoint_volume(id)?.SetMasterVolumeLevel(decibels, std::ptr::null())? };
        Ok(())
    }
}

fn windows_role(role: Role) -> windows::Win32::Media::Audio::ERole {
    match role {
        Role::Console => eConsole,
        Role::Multimedia => eMultimedia,
        Role::Communications => eCommunications,
    }
}

fn enumerator() -> Result<IMMDeviceEnumerator> {
    // SAFETY: o COM está iniciado nesta thread, e o tipo de retorno define o IID pedido.
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

fn endpoint_volume(id: &str) -> Result<IAudioEndpointVolume> {
    // SAFETY: a `HSTRING` termina em zero e vive até o fim da chamada; `Activate` recebe o IID do
    // tipo de retorno.
    unsafe { enumerator()?.GetDevice(&HSTRING::from(id))?.Activate(CLSCTX_ALL, None) }
}

fn device_id(device: &IMMDevice) -> Result<DeviceId> {
    // SAFETY: `GetId` devolve uma string do COM que passa a ser nossa.
    unsafe { Ok(take_string(device.GetId()?)) }
}

/// Copia e libera uma string alocada pelo COM.
///
/// # Safety
/// `text` precisa ser uma string válida terminada em zero, alocada pelo COM e sem outro dono.
unsafe fn take_string(text: PWSTR) -> String {
    // SAFETY: garantido por quem chama; depois de liberada, `text` não é mais usada.
    unsafe {
        let copy = String::from_utf16_lossy(text.as_wide());
        CoTaskMemFree(Some(text.as_ptr().cast()));
        copy
    }
}

fn kind(device: &IMMDevice) -> OutputKind {
    // SAFETY: só leitura, com um objeto COM válido.
    let Ok(properties) = (unsafe { device.OpenPropertyStore(STGM_READ) }) else {
        return OutputKind::OtherPhysical;
    };
    if is_virtual(&properties) {
        return OutputKind::Virtual;
    }
    match form_factor(&properties) {
        Some(form) if [Speakers, Headphones, Headset].contains(&form) => OutputKind::Speakers,
        Some(form) if form == DigitalAudioDisplayDevice => OutputKind::Display,
        _ => OutputKind::OtherPhysical,
    }
}

/// Cabos virtuais e o Sonar são criados por software, sem um barramento como USB ou HDAUDIO.
fn is_virtual(properties: &IPropertyStore) -> bool {
    property(properties, &PKEY_Device_EnumeratorName)
        // SAFETY: `value` é válido, e a string devolvida é nossa.
        .and_then(|value| unsafe { PropVariantToStringAlloc(&value).map(|text| take_string(text)) })
        .is_ok_and(|bus| ["ROOT", "SWD"].iter().any(|name| bus.eq_ignore_ascii_case(name)))
}

fn form_factor(properties: &IPropertyStore) -> Option<EndpointFormFactor> {
    let value = property(properties, &PKEY_AudioEndpoint_FormFactor).ok()?;
    // SAFETY: `value` é válido durante a chamada.
    let number = unsafe { PropVariantToUInt32(&value) }.ok()?;
    Some(EndpointFormFactor(number as i32))
}

fn property(properties: &IPropertyStore, key: &PROPERTYKEY) -> Result<PROPVARIANT> {
    // SAFETY: `key` é válida durante a chamada; o `PROPVARIANT` devolvido se libera sozinho.
    unsafe { properties.GetValue(key) }
}
