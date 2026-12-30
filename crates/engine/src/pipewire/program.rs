//! Qual programa está por trás de um fluxo.

use telstar_core::SYSTEM_SOUNDS;

use super::world::Properties;
use crate::system_sounds;

/// Executam programas de outros: o nome que importa é o que o programa deu a si mesmo.
const RUNNERS: [&str; 5] = ["wine", "java", "python", "electron", "node"];
/// Nomes de bibliotecas de som, que não dizem qual é o programa.
const GENERIC_NAMES: [&str; 4] = ["WEBRTC VoiceEngine", "Chromium", "ALSA plug-in", "audio-src"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    /// Em minúsculas, a chave das rotas.
    pub executable: String,
    pub display_name: String,
}

/// O fluxo diz menos que a conexão do programa em alguns casos, e mais em outros.
pub fn identify(stream: &Properties, client: Option<&Properties>) -> Program {
    let get = |key: &str| {
        [Some(stream), client]
            .into_iter()
            .flatten()
            .find_map(|properties| properties.get(key).filter(|value| !value.is_empty()))
            .map(String::as_str)
    };
    if matches!(get("media.role"), Some("event" | "Notification")) {
        return Program {
            executable: SYSTEM_SOUNDS.into(),
            display_name: system_sounds::DISPLAY_NAME.into(),
        };
    }
    let name = get("application.name").or_else(|| get("node.name")).unwrap_or("desconhecido");
    let binary = get("application.process.binary")
        .filter(|binary| !RUNNERS.iter().any(|runner| binary.to_lowercase().starts_with(runner)))
        .unwrap_or(name);
    let is_generic = GENERIC_NAMES.iter().any(|generic| name.starts_with(generic));
    Program {
        executable: binary.to_lowercase(),
        display_name: if is_generic { capitalize(binary) } else { name.into() },
    }
}

fn capitalize(name: &str) -> String {
    let mut letters = name.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn properties(pairs: &[(&str, &str)]) -> Properties {
        pairs.iter().map(|(key, value)| ((*key).into(), (*value).into())).collect()
    }

    fn program(name: &str, binary: &str) -> (String, String) {
        let stream = properties(&[("application.name", name)]);
        let client = properties(&[("application.process.binary", binary)]);
        let Program { executable, display_name } = identify(&stream, Some(&client));
        (executable, display_name)
    }

    #[test]
    fn a_program_is_known_by_its_binary() {
        assert_eq!(program("Firefox", "firefox-bin"), ("firefox-bin".into(), "Firefox".into()));
        assert_eq!(
            program("WEBRTC VoiceEngine", "Discord"),
            ("discord".into(), "Discord".into()),
            "o nome da biblioteca não aparece"
        );
    }

    #[test]
    fn a_windows_game_keeps_its_own_name() {
        let expected = ("pathofexile.exe".into(), "PathOfExile.exe".into());
        assert_eq!(program("PathOfExile.exe", "wine64-preloader"), expected);
    }

    #[test]
    fn notifications_are_one_source() {
        let alert = properties(&[("media.role", "event"), ("application.name", "canberra")]);
        assert_eq!(identify(&alert, None).executable, SYSTEM_SOUNDS);
    }
}
