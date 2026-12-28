//! `IPolicyConfig`: a única forma de trocar a saída padrão, e a Microsoft não a documenta.
//!
//! IID e ordem dos métodos conferidos com EarTrumpet, SoundSwitch e Sunshine. Vale do Windows 7
//! em diante, menos nas duas primeiras versões do Windows 10 (1507 e 1511), que usam outros IIDs.

#![allow(non_snake_case)]

use std::ffi::c_void;

use windows::Win32::Media::Audio::ERole;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
use windows_core::{interface, IUnknown, IUnknown_Vtbl, Result, GUID, HRESULT, HSTRING, PCWSTR};

const POLICY_CONFIG_CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

/// Só `SetDefaultEndpoint` é usado. Os dez anteriores existem para ele cair na posição certa da
/// tabela de funções, então a ordem não pode mudar.
#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: IUnknown {
    fn GetMixFormat(&self, device: PCWSTR, format: *mut c_void) -> HRESULT;
    fn GetDeviceFormat(&self, device: PCWSTR, default: i32, format: *mut c_void) -> HRESULT;
    fn ResetDeviceFormat(&self, device: PCWSTR) -> HRESULT;
    fn SetDeviceFormat(&self, device: PCWSTR, endpoint: *mut c_void, mix: *mut c_void) -> HRESULT;
    fn GetProcessingPeriod(
        &self,
        device: PCWSTR,
        default: i32,
        period: *mut i64,
        minimum: *mut i64,
    ) -> HRESULT;
    fn SetProcessingPeriod(&self, device: PCWSTR, period: *mut i64) -> HRESULT;
    fn GetShareMode(&self, device: PCWSTR, mode: *mut c_void) -> HRESULT;
    fn SetShareMode(&self, device: PCWSTR, mode: *mut c_void) -> HRESULT;
    fn GetPropertyValue(
        &self,
        device: PCWSTR,
        fx_store: i32,
        key: *const c_void,
        value: *mut c_void,
    ) -> HRESULT;
    fn SetPropertyValue(
        &self,
        device: PCWSTR,
        fx_store: i32,
        key: *const c_void,
        value: *mut c_void,
    ) -> HRESULT;
    fn SetDefaultEndpoint(&self, device: PCWSTR, role: ERole) -> HRESULT;
}

pub struct PolicyConfig(IPolicyConfig);

impl PolicyConfig {
    /// Cria o objeto e confirma que ele atende a interface. Não muda nada no Windows.
    pub fn new() -> Result<Self> {
        // SAFETY: o COM está iniciado nesta thread (`ComGuard`), e o `windows` pede ao objeto o
        // IID declarado acima, então um IID errado vira erro, e não um ponteiro inválido.
        unsafe { CoCreateInstance(&POLICY_CONFIG_CLIENT, None, CLSCTX_ALL) }.map(Self)
    }

    pub fn set_default(&self, device: &str, role: ERole) -> Result<()> {
        let device = HSTRING::from(device);
        // SAFETY: a assinatura e a posição na tabela foram conferidas (ver o topo do módulo), e
        // `device` é uma string terminada em zero que vive até o fim da chamada.
        unsafe { self.0.SetDefaultEndpoint(PCWSTR(device.as_ptr()), role) }.ok()
    }
}
