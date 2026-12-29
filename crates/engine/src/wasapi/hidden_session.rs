//! Sessão que não aparece no mixer de volume do Windows.
//!
//! Sem ela, o Telstar aparece uma vez por dispositivo: os cabos têm saída própria, e a captura de um
//! programa cria uma sessão em cada dispositivo em uso.
//!
//! A biblioteca `wasapi` não expõe a opção e proíbe abrir um fluxo por fora dela. Então um fluxo
//! mudo, nunca iniciado, cria a sessão já escondida, e os fluxos de verdade entram nela pelo GUID.
//! É só aparência: se falhar, o som toca do mesmo jeito.

use std::collections::BTreeMap;

use ::wasapi::Device;
use telstar_core::{DeviceId, Devices};
use windows::{
    core::{Interface, Result, GUID},
    Win32::{
        Media::Audio::{
            IAudioClient, IMMDevice, AUDCLNT_SESSIONFLAGS_DISPLAY_HIDE, AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_NOPERSIST,
        },
        System::Com::{CoTaskMemFree, CLSCTX_ALL},
    },
};

use super::devices;

/// Fixo, para o Windows não guardar uma sessão nova a cada abertura.
const SESSION: u128 = 0x6f0f4c1e_7c1b_4d0e_9a53_2d5e8b7f3a90;

/// No tipo que a biblioteca `wasapi` recebe.
pub const HIDDEN_SESSION: windows_core::GUID = windows_core::GUID::from_u128(SESSION);

/// Mantém a sessão escondida nos dispositivos do mixer, que o motor já usa de qualquer forma. Nos
/// outros, um fluxo aberto atrapalharia programas em modo exclusivo.
#[derive(Default)]
pub struct HiddenSessions {
    owners: BTreeMap<DeviceId, IAudioClient>,
}

impl HiddenSessions {
    /// Precisa vir antes de abrir fluxos: quem cria a sessão decide se ela aparece.
    pub fn maintain(&mut self, devices: &Devices) {
        let wanted = [
            &devices.sink,
            &devices.monitor,
            &devices.stream,
            &devices.virtual_microphone,
            &devices.calls,
        ];
        self.owners.retain(|id, owner| wanted.contains(&&Some(id.clone())) && is_alive(owner));
        for id in wanted.into_iter().flatten() {
            if self.owners.contains_key(id) {
                continue;
            }
            let Ok(device) = devices::open(id) else { continue };
            match create(&device) {
                Ok(owner) => drop(self.owners.insert(id.clone(), owner)),
                Err(error) => tracing::debug!(%error, "sessão visível no mixer do Windows"),
            }
        }
    }
}

/// Depois de um dispositivo sair e voltar, o fluxo antigo não serve mais.
fn is_alive(owner: &IAudioClient) -> bool {
    // SAFETY: só leitura, com um objeto COM válido.
    unsafe { owner.GetCurrentPadding() }.is_ok()
}

fn create(device: &Device) -> Result<IAudioClient> {
    let device = device.as_raw();
    // SAFETY: `as_raw` devolve um `IMMDevice` válido enquanto o `Device` de quem chamou viver. O
    // formato vem do Windows, só é lido e é liberado uma vez.
    unsafe {
        let device = IMMDevice::from_raw_borrowed(&device).expect("dispositivo aberto");
        let owner: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
        let format = owner.GetMixFormat()?;
        let created = owner.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_SESSIONFLAGS_DISPLAY_HIDE | AUDCLNT_STREAMFLAGS_NOPERSIST,
            0,
            0,
            format,
            Some(&GUID::from_u128(SESSION)),
        );
        CoTaskMemFree(Some(format.cast()));
        created.map(|()| owner)
    }
}
