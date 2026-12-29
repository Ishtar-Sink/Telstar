use serde::{Deserialize, Serialize};

pub const BAND_COUNT: usize = 10;
/// Centro de cada faixa, em Hz.
pub const BAND_FREQUENCIES: [f32; BAND_COUNT] =
    [32.0, 64.0, 125.0, 250.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0, 16_000.0];
/// Quanto uma faixa pode subir ou descer, em dB.
pub const MAX_BAND_DB: f32 = 12.0;

pub type PresetId = String;
pub type Bands = [f32; BAND_COUNT];

const FLAT: &str = "flat";

/// O equalizador de um canal, igual nas duas mixagens.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Equalizer {
    /// O ajuste em uso; vazio depois de mexer numa faixa à mão.
    pub preset: Option<PresetId>,
    /// Ganho de cada faixa, em dB.
    pub bands: Bands,
}

impl Default for Equalizer {
    fn default() -> Self {
        Self { preset: Some(FLAT.into()), bands: [0.0; BAND_COUNT] }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PresetGroup {
    General,
    Game,
    Music,
    Voice,
    /// Salvo pelo usuário.
    Custom,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EqualizerPreset {
    pub id: PresetId,
    pub name: String,
    pub group: PresetGroup,
    pub bands: Bands,
}

/// Ajustes que vêm com o app. Qualquer canal pode usar qualquer um; o grupo só organiza a lista.
pub fn built_in_presets() -> Vec<EqualizerPreset> {
    use PresetGroup::{Game, General, Music, Voice};
    let preset = |id: &str, name: &str, group, bands| EqualizerPreset {
        id: id.into(),
        name: name.into(),
        group,
        bands,
    };
    vec![
        preset(FLAT, "Plano", General, [0.0; BAND_COUNT]),
        preset(
            "night",
            "Noturno",
            General,
            [-8.0, -6.0, -4.0, -1.0, 0.0, 1.0, 1.0, 0.0, -2.0, -3.0],
        ),
        preset("footsteps", "Passos", Game, [-6.0, -5.0, -3.0, -1.0, 0.0, 1.0, 4.0, 5.0, 3.0, 0.0]),
        preset("immersive", "Imersivo", Game, [4.0, 4.0, 3.0, 0.0, -1.0, 0.0, 1.0, 2.0, 3.0, 3.0]),
        preset(
            "soft-shots",
            "Tiros suaves",
            Game,
            [-2.0, -2.0, -1.0, 0.0, 0.0, 0.0, -2.0, -4.0, -4.0, -3.0],
        ),
        preset("bass", "Mais graves", Music, [6.0, 5.0, 3.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        preset(
            "electronic",
            "Eletrônica",
            Music,
            [5.0, 4.0, 1.0, -1.0, -2.0, 0.0, 1.0, 2.0, 3.0, 4.0],
        ),
        preset("rock", "Rock", Music, [4.0, 3.0, 1.0, -1.0, -1.0, 1.0, 2.0, 3.0, 3.0, 2.0]),
        preset("acoustic", "Acústico", Music, [1.0, 2.0, 2.0, 1.0, 0.0, 0.0, 1.0, 2.0, 2.0, 1.0]),
        preset(
            "clear-voice",
            "Voz clara",
            Voice,
            [-12.0, -8.0, -3.0, -2.0, 0.0, 1.0, 3.0, 4.0, 2.0, 0.0],
        ),
        preset(
            "warm-voice",
            "Voz encorpada",
            Voice,
            [-12.0, -4.0, 3.0, 2.0, 0.0, 0.0, 1.0, 2.0, 1.0, 0.0],
        ),
        preset(
            "radio",
            "Rádio",
            Voice,
            [-12.0, -12.0, -10.0, -4.0, 2.0, 4.0, 4.0, 0.0, -10.0, -12.0],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn built_in_presets_have_unique_ids_and_stay_in_range() {
        let presets = built_in_presets();
        let ids: BTreeSet<_> = presets.iter().map(|preset| &preset.id).collect();
        assert_eq!(ids.len(), presets.len());
        assert!(presets.iter().flat_map(|it| it.bands).all(|gain| gain.abs() <= MAX_BAND_DB));
        assert_eq!(Some(&presets[0].id), Equalizer::default().preset.as_ref());
    }
}
