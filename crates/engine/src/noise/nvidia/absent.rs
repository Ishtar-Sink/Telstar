//! Fora do Windows o componente não existe.

use super::Voice;

pub enum Effect {}

impl Effect {
    pub fn open() -> Result<Self, String> {
        Err("o componente só existe no Windows".into())
    }

    pub fn run(&mut self, _input: &Voice) -> Result<Voice, String> {
        match *self {}
    }

    pub fn close(self) {
        match self {}
    }
}

pub fn is_installed() -> bool {
    false
}
