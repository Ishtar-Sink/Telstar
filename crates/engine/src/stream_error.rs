use crate::status::RoleState;

/// Falha em palavras que a interface pode mostrar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamError(pub String);

impl StreamError {
    pub fn disconnected() -> Self {
        Self("O dispositivo está desconectado ou desativado.".into())
    }

    pub fn stalled() -> Self {
        Self("O dispositivo parou de responder.".into())
    }

    pub fn loops_back() -> Self {
        Self(
            "Este é o mesmo dispositivo da entrada dos programas, e o som ficaria em círculo. \
             Escolha outro."
                .into(),
        )
    }

    pub fn already_taken() -> Self {
        Self("Este dispositivo já tem outra função no Telstar.".into())
    }
}

impl From<StreamError> for RoleState {
    fn from(StreamError(reason): StreamError) -> Self {
        Self::Failed(reason)
    }
}

impl From<String> for StreamError {
    fn from(message: String) -> Self {
        Self(message)
    }
}
