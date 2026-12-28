use std::sync::{Mutex, MutexGuard, PoisonError};

/// Um pânico em outra thread não pode deixar o mixer sem controle. O estado só é trocado
/// inteiro, então o valor sob um mutex envenenado continua coerente.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
