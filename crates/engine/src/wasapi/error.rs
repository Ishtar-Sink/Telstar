use ::wasapi::{
    WasapiError, AUDCLNT_E_DEVICE_INVALIDATED, AUDCLNT_E_DEVICE_IN_USE,
    AUDCLNT_E_EXCLUSIVE_MODE_ONLY, AUDCLNT_E_RESOURCES_INVALIDATED, AUDCLNT_E_SERVICE_NOT_RUNNING,
    AUDCLNT_E_UNSUPPORTED_FORMAT, HRESULT,
};

pub use crate::stream_error::StreamError;

const ACCESS_DENIED: HRESULT = HRESULT(0x8007_0005_u32 as i32);
const NOT_FOUND: HRESULT = HRESULT(0x8007_0490_u32 as i32);

impl From<WasapiError> for StreamError {
    fn from(error: WasapiError) -> Self {
        let WasapiError::Windows(source) = &error else {
            return Self(format!("Erro de áudio: {error}"));
        };
        let code = source.code();
        let message = match code {
            NOT_FOUND => return Self::disconnected(),
            AUDCLNT_E_DEVICE_INVALIDATED | AUDCLNT_E_RESOURCES_INVALIDATED => {
                "O dispositivo foi desconectado ou reconfigurado."
            }
            AUDCLNT_E_DEVICE_IN_USE | AUDCLNT_E_EXCLUSIVE_MODE_ONLY => {
                "Outro programa está usando o dispositivo em modo exclusivo."
            }
            AUDCLNT_E_SERVICE_NOT_RUNNING => "O serviço de áudio do Windows está parado.",
            AUDCLNT_E_UNSUPPORTED_FORMAT => "O dispositivo não aceita o formato de som do motor.",
            ACCESS_DENIED => {
                "O Windows negou o acesso. No microfone, confira as permissões de privacidade."
            }
            _ => return Self(format!("Erro de áudio do Windows ({:#010x}).", code.0)),
        };
        Self(message.into())
    }
}
