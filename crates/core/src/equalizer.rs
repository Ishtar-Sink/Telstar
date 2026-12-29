use serde::{Deserialize, Deserializer, Serialize};

pub const BAND_COUNT: usize = 31;
/// Centro de cada faixa, em Hz: os terços de oitava da norma ISO 266.
pub const BAND_FREQUENCIES: [f32; BAND_COUNT] = [
    20.0, 25.0, 31.5, 40.0, 50.0, 63.0, 80.0, 100.0, 125.0, 160.0, 200.0, 250.0, 315.0, 400.0,
    500.0, 630.0, 800.0, 1_000.0, 1_250.0, 1_600.0, 2_000.0, 2_500.0, 3_150.0, 4_000.0, 5_000.0,
    6_300.0, 8_000.0, 10_000.0, 12_500.0, 16_000.0, 20_000.0,
];
/// Quanto uma faixa pode subir ou descer, em dB.
pub const MAX_BAND_DB: f32 = 12.0;

pub type PresetId = String;
pub type Bands = [f32; BAND_COUNT];

const OCTAVE_COUNT: usize = 10;
/// Ganhos em oitavas, de 31,5 Hz a 16 kHz. Assim um ajuste cabe numa linha, e era assim que o
/// equalizador guardava as faixas até a 0.3.0.
pub(crate) type Octaves = [f32; OCTAVE_COUNT];

const FIRST_OCTAVE: usize = 2;
const BANDS_PER_OCTAVE: usize = 3;

pub(crate) const FLAT: &str = "flat";

/// Liga as oitavas por retas. Fora delas, vale o ganho da ponta.
pub(crate) fn from_octaves(octaves: &Octaves) -> Bands {
    std::array::from_fn(|band| {
        let distance = band.saturating_sub(FIRST_OCTAVE);
        let octave = (distance / BANDS_PER_OCTAVE).min(OCTAVE_COUNT - 1);
        let next = (octave + 1).min(OCTAVE_COUNT - 1);
        let part = (distance % BANDS_PER_OCTAVE) as f32 / BANDS_PER_OCTAVE as f32;
        octaves[octave] + (octaves[next] - octaves[octave]) * part
    })
}

/// Lê as faixas de hoje e também as dez de antes da 0.4.0.
pub(crate) fn deserialize_bands<'de, D: Deserializer<'de>>(source: D) -> Result<Bands, D::Error> {
    let gains = Vec::<f32>::deserialize(source)?;
    if let Ok(octaves) = Octaves::try_from(gains.as_slice()) {
        return Ok(from_octaves(&octaves));
    }
    Bands::try_from(gains.as_slice()).map_err(|_| {
        serde::de::Error::invalid_length(gains.len(), &format!("{BAND_COUNT} faixas").as_str())
    })
}

/// O equalizador de um canal, igual nas duas mixagens.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Equalizer {
    /// O ajuste em uso; vazio depois de mexer numa faixa à mão.
    pub preset: Option<PresetId>,
    /// Ganho de cada faixa, em dB.
    #[serde(deserialize_with = "deserialize_bands")]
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
    /// Filmes, séries e vídeos.
    Video,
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
    #[serde(deserialize_with = "deserialize_bands")]
    pub bands: Bands,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn octaves_keep_their_gains_and_the_bands_between_them_are_gradual() {
        let mut octaves = [0.0; OCTAVE_COUNT];
        octaves[0] = 6.0;
        octaves[9] = -3.0;
        let bands = from_octaves(&octaves);
        assert_eq!(bands[..6], [6.0, 6.0, 6.0, 4.0, 2.0, 0.0]);
        assert_eq!(bands[26..], [0.0, -1.0, -2.0, -3.0, -3.0]);
    }

    #[test]
    fn a_state_from_before_the_third_octaves_still_opens() {
        let old = r#"{"preset":"preset-1","bands":[6,0,0,0,0,0,0,0,0,0]}"#;
        let equalizer: Equalizer = serde_json::from_str(old).unwrap();
        assert_eq!(equalizer.bands[2], 6.0);
        assert_eq!(equalizer.bands[5], 0.0);

        let saved = serde_json::to_string(&equalizer).unwrap();
        assert_eq!(serde_json::from_str::<Equalizer>(&saved).unwrap(), equalizer);
        assert!(serde_json::from_str::<Equalizer>(r#"{"bands":[1,2]}"#).is_err());
    }
}
