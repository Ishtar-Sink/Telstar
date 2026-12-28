use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
use windows::Win32::System::Threading::CreateMutexW;
use windows_core::w;

use crate::ports::PortResult;

/// Um vigia por sessão do Windows, enquanto este valor existir.
pub struct SingleInstance(HANDLE);

impl SingleInstance {
    /// `None` se já houver outro vigia.
    pub fn acquire() -> PortResult<Option<Self>> {
        // SAFETY: o nome é uma constante terminada em zero. `GetLastError` vem logo em seguida,
        // sem outra chamada no meio que troque o código.
        let (mutex, already_exists) = unsafe {
            let mutex = CreateMutexW(None, false, w!("Local\\dev.ishtarsink.telstar.guardian"))?;
            (mutex, GetLastError() == ERROR_ALREADY_EXISTS)
        };
        let instance = Self(mutex);
        Ok((!already_exists).then_some(instance))
    }
}

impl Drop for SingleInstance {
    fn drop(&mut self) {
        // SAFETY: o identificador veio de `CreateMutexW` e só é fechado aqui.
        let _ = unsafe { CloseHandle(self.0) };
    }
}
