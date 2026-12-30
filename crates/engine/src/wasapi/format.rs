use ::wasapi::{AudioClient, Direction, Handle, SampleType, StreamMode, WasapiError, WaveFormat};
use bytemuck::Pod;
use windows_core::GUID;

use crate::frame::SAMPLE_RATE;

/// Abre em modo compartilhado, por eventos, em 48 kHz; o Windows converte o resto.
/// Sem `session`, o fluxo fica na sessão comum do app.
pub fn initialize<const CHANNELS: usize>(
    client: &mut AudioClient,
    direction: Direction,
    session: Option<GUID>,
) -> Result<Handle, WasapiError> {
    let format = WaveFormat::new(32, 32, SampleType::Float, SAMPLE_RATE, CHANNELS, None);
    let mode = StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: 0 };
    client.initialize_client(&format, direction, mode, session)?;
    client.set_get_eventhandle()
}

pub fn as_bytes<F: Pod>(frames: &[F]) -> &[u8] {
    bytemuck::cast_slice(frames)
}

pub fn as_bytes_mut<F: Pod>(frames: &mut [F]) -> &mut [u8] {
    bytemuck::cast_slice_mut(frames)
}
