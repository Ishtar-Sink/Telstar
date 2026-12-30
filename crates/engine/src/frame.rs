/// Um instante de som: esquerda e direita.
pub type Frame = [f32; 2];

pub const SILENCE: Frame = [0.0; 2];
pub const SAMPLE_RATE: usize = 48_000;

/// Folga acima da escala: um programa pode passar de 1,0 e o limitador cuida disso, mas lixo de
/// memória não pode chegar aos filtros.
const MAX_INPUT: f32 = 8.0;

pub const fn milliseconds(ms: usize) -> usize {
    ms * SAMPLE_RATE / 1000
}

/// Troca NaN e infinito por silêncio: um só deles contaminaria para sempre os filtros com memória.
pub fn sanitize(sample: f32) -> f32 {
    if sample.is_finite() {
        sample.clamp(-MAX_INPUT, MAX_INPUT)
    } else {
        0.0
    }
}

/// Os quadros como o sistema de som os entrega: amostras de 32 bits intercaladas.
pub fn as_bytes<F: bytemuck::Pod>(frames: &[F]) -> &[u8] {
    bytemuck::cast_slice(frames)
}

pub fn as_bytes_mut<F: bytemuck::Pod>(frames: &mut [F]) -> &mut [u8] {
    bytemuck::cast_slice_mut(frames)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_samples_become_silence() {
        assert_eq!(sanitize(f32::NAN), 0.0);
        assert_eq!(sanitize(f32::NEG_INFINITY), 0.0);
        assert_eq!(sanitize(1e20), MAX_INPUT);
        assert_eq!(sanitize(-0.3), -0.3);
    }
}
