use crate::equalizer::{from_octaves, EqualizerPreset, Octaves, PresetGroup, FLAT};

use PresetGroup::{Game, General, Music, Video, Voice};

type Row = (&'static str, &'static str, PresetGroup, Octaves);

/// Ganhos em 31, 63, 125, 250 e 500 Hz, e em 1, 2, 4, 8 e 16 kHz.
#[rustfmt::skip]
const PRESETS: &[Row] = &[
    (FLAT, "Plano", General, [0.0; 10]),
    ("bass", "Mais graves", General, [6.0, 5.0, 3.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ("less-bass", "Menos graves", General, [-8.0, -6.0, -4.0, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ("treble", "Mais agudos", General, [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 3.0, 5.0, 6.0]),
    ("soft-treble", "Agudos suaves", General, [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, -3.0, -5.0, -6.0]),
    ("low-volume", "Volume baixo", General, [6.0, 5.0, 3.0, 1.0, 0.0, 0.0, 1.0, 2.0, 4.0, 5.0]),
    ("small-speakers", "Caixas pequenas", General, [-10.0, -4.0, 3.0, 3.0, 1.0, 0.0, 1.0, 2.0, 2.0, 1.0]),
    ("night", "Noturno", General, [-8.0, -6.0, -4.0, -1.0, 0.0, 1.0, 1.0, 0.0, -2.0, -3.0]),

    ("footsteps", "Passos", Game, [-6.0, -5.0, -3.0, -1.0, 0.0, 1.0, 4.0, 5.0, 3.0, 0.0]),
    ("competitive", "Competitivo", Game, [-8.0, -6.0, -3.0, 0.0, 1.0, 2.0, 3.0, 4.0, 2.0, -1.0]),
    ("soft-shots", "Tiros suaves", Game, [-2.0, -2.0, -1.0, 0.0, 0.0, 0.0, -2.0, -4.0, -4.0, -3.0]),
    ("immersive", "Imersivo", Game, [4.0, 4.0, 3.0, 0.0, -1.0, 0.0, 1.0, 2.0, 3.0, 3.0]),
    ("role-playing", "RPG e aventura", Game, [3.0, 3.0, 1.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0, 2.0]),
    ("horror", "Terror", Game, [5.0, 4.0, 2.0, 0.0, -1.0, 0.0, 2.0, 3.0, 4.0, 3.0]),
    ("racing", "Corrida", Game, [4.0, 5.0, 3.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, -1.0]),

    ("pop", "Pop", Music, [2.0, 3.0, 2.0, 0.0, -1.0, 1.0, 2.0, 2.0, 3.0, 3.0]),
    ("rock", "Rock", Music, [4.0, 3.0, 1.0, -1.0, -1.0, 1.0, 2.0, 3.0, 3.0, 2.0]),
    ("metal", "Metal", Music, [4.0, 4.0, 1.0, -2.0, -3.0, -1.0, 2.0, 4.0, 3.0, 2.0]),
    ("indie", "Indie", Music, [1.0, 2.0, 1.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0, 3.0]),
    ("electronic", "Eletrônica", Music, [5.0, 4.0, 1.0, -1.0, -2.0, 0.0, 1.0, 2.0, 3.0, 4.0]),
    ("hip-hop", "Hip-hop e trap", Music, [6.0, 5.0, 2.0, 0.0, -1.0, 0.0, 1.0, 1.0, 2.0, 3.0]),
    ("funk", "Funk", Music, [5.0, 6.0, 3.0, 0.0, -1.0, 1.0, 2.0, 2.0, 2.0, 2.0]),
    ("rnb", "R&B e soul", Music, [4.0, 5.0, 3.0, 1.0, -1.0, 0.0, 1.0, 1.0, 2.0, 3.0]),
    ("sertanejo", "Sertanejo", Music, [1.0, 2.0, 2.0, 1.0, 0.0, 1.0, 3.0, 2.0, 2.0, 2.0]),
    ("samba", "Samba e pagode", Music, [2.0, 3.0, 2.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 2.0]),
    ("mpb", "MPB e bossa", Music, [0.0, 1.0, 2.0, 1.0, 0.0, 1.0, 1.0, 1.0, 1.0, 2.0]),
    ("forro", "Forró e piseiro", Music, [3.0, 4.0, 2.0, 0.0, 0.0, 1.0, 2.0, 2.0, 3.0, 2.0]),
    ("reggae", "Reggae", Music, [4.0, 5.0, 2.0, 0.0, -1.0, 0.0, 1.0, 2.0, 1.0, 1.0]),
    ("gospel", "Gospel", Music, [1.0, 2.0, 1.0, 0.0, 0.0, 2.0, 3.0, 2.0, 2.0, 2.0]),
    ("jazz", "Jazz e blues", Music, [2.0, 2.0, 1.0, 1.0, -1.0, -1.0, 0.0, 1.0, 2.0, 3.0]),
    ("classical", "Clássica", Music, [1.0, 1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 2.0, 3.0]),
    ("acoustic", "Acústico", Music, [1.0, 2.0, 2.0, 1.0, 0.0, 0.0, 1.0, 2.0, 2.0, 1.0]),
    ("lo-fi", "Lo-fi", Music, [1.0, 3.0, 3.0, 1.0, 0.0, 0.0, -1.0, -3.0, -5.0, -7.0]),
    ("live-show", "Show ao vivo", Music, [2.0, 3.0, 0.0, -2.0, -1.0, 1.0, 2.0, 2.0, 2.0, 1.0]),

    ("movies", "Filmes", Video, [4.0, 4.0, 2.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0, 2.0]),
    ("action-movies", "Filmes de ação", Video, [6.0, 5.0, 3.0, 0.0, -1.0, 1.0, 2.0, 2.0, 1.0, 1.0]),
    ("series", "Séries", Video, [1.0, 1.0, 0.0, -1.0, 0.0, 2.0, 3.0, 2.0, 1.0, 1.0]),
    ("dialogue", "Diálogo claro", Video, [-6.0, -4.0, -3.0, -2.0, 0.0, 3.0, 4.0, 3.0, 0.0, -1.0]),
    ("anime", "Anime", Video, [2.0, 3.0, 1.0, 0.0, 0.0, 2.0, 1.0, 0.0, 1.0, 2.0]),
    ("documentary", "Documentário", Video, [0.0, 1.0, 1.0, 0.0, 0.0, 2.0, 2.0, 1.0, 1.0, 1.0]),
    ("videos", "Vídeos da internet", Video, [-3.0, 0.0, 1.0, 0.0, 0.0, 1.0, 2.0, 2.0, 0.0, -1.0]),
    ("podcast", "Podcast", Video, [-8.0, -3.0, 1.0, 1.0, 0.0, 1.0, 3.0, 2.0, 0.0, -2.0]),
    ("lessons", "Aulas e reuniões", Video, [-12.0, -8.0, -4.0, -1.0, 0.0, 2.0, 4.0, 3.0, -1.0, -4.0]),
    ("sports", "Esportes", Video, [0.0, 1.0, 0.0, -1.0, 0.0, 2.0, 3.0, 1.0, 1.0, 0.0]),

    ("clear-voice", "Voz clara", Voice, [-12.0, -8.0, -3.0, -2.0, 0.0, 1.0, 3.0, 4.0, 2.0, 0.0]),
    ("warm-voice", "Voz encorpada", Voice, [-12.0, -4.0, 3.0, 2.0, 0.0, 0.0, 1.0, 2.0, 1.0, 0.0]),
    ("narration", "Locução", Voice, [-12.0, -2.0, 3.0, 1.0, -2.0, 0.0, 2.0, 3.0, 2.0, 2.0]),
    ("less-boom", "Menos abafada", Voice, [-12.0, -8.0, -5.0, -4.0, -2.0, 0.0, 2.0, 3.0, 2.0, 1.0]),
    ("less-hiss", "Menos chiado no S", Voice, [-12.0, -4.0, 0.0, 0.0, 0.0, 0.0, 1.0, -1.0, -5.0, -3.0]),
    ("headset-mic", "Microfone de headset", Voice, [-12.0, -4.0, 3.0, 3.0, 0.0, -1.0, -1.0, 2.0, 3.0, 2.0]),
    ("radio", "Rádio", Voice, [-12.0, -12.0, -10.0, -4.0, 2.0, 4.0, 4.0, 0.0, -10.0, -12.0]),
];

/// Ajustes que vêm com o app. Qualquer canal pode usar qualquer um; o grupo só organiza a lista.
pub fn built_in_presets() -> Vec<EqualizerPreset> {
    let expand = |(id, name, group, octaves): &Row| EqualizerPreset {
        id: (*id).into(),
        name: (*name).into(),
        group: *group,
        bands: from_octaves(octaves),
    };
    PRESETS.iter().map(expand).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::{Equalizer, MAX_BAND_DB};

    #[test]
    fn built_in_presets_are_distinct_and_stay_in_range() {
        let presets = built_in_presets();
        let ids: BTreeSet<_> = presets.iter().map(|preset| &preset.id).collect();
        let names: BTreeSet<_> = presets.iter().map(|preset| &preset.name).collect();
        assert_eq!((ids.len(), names.len()), (presets.len(), presets.len()));
        assert!(presets.iter().flat_map(|it| it.bands).all(|gain| gain.abs() <= MAX_BAND_DB));
        assert_eq!(Some(&presets[0].id), Equalizer::default().preset.as_ref());
    }
}
