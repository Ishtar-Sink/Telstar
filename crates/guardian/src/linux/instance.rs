use std::env;
use std::fs::{File, TryLockError};
use std::path::PathBuf;

use crate::ports::PortResult;

/// Um vigia por sessão, enquanto este valor existir. O sistema solta a trava até numa queda.
pub struct SingleInstance(#[allow(dead_code)] File);

impl SingleInstance {
    /// `None` se já houver outro vigia.
    pub fn acquire() -> PortResult<Option<Self>> {
        let folder = env::var_os("XDG_RUNTIME_DIR").map_or_else(env::temp_dir, PathBuf::from);
        let file = File::create(folder.join("dev.ishtarsink.telstar.guardian.lock"))?;
        match file.try_lock() {
            Ok(()) => Ok(Some(Self(file))),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(error.into()),
        }
    }
}
