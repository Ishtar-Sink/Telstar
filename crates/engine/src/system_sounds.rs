//! Sons do próprio Windows.
//!
//! O Windows não diz quem toca um aviso, mas sempre são os mesmos processos: o `taskhostw.exe` nos
//! alertas clássicos e o `ShellExperienceHost.exe` nas notificações. Um aviso acaba antes de dar
//! tempo de abrir uma captura, então eles são capturados desde que aparecem.

use telstar_core::SYSTEM_SOUNDS;

use crate::capture_plan::{ProcessId, ProcessTable};

pub const DISPLAY_NAME: &str = "Sons do sistema";
/// Em minúsculas, como em [`crate::capture_plan::ProcessInfo::executable`].
const HOSTS: [&str; 2] = ["taskhostw.exe", "shellexperiencehost.exe"];

pub fn is_host(executable: &str) -> bool {
    HOSTS.contains(&executable)
}

/// Nome pelo qual a mesa conhece um programa: os sons do Windows formam uma origem só.
pub fn source_name(executable: &str) -> &str {
    if is_host(executable) {
        SYSTEM_SOUNDS
    } else {
        executable
    }
}

/// Processos a capturar mesmo sem sessão visível.
///
/// Os avisos tocam sempre na saída padrão do Windows. Se ela não é a entrada dos programas, o aviso
/// já sai direto nas caixas, e capturá-lo o tocaria duas vezes.
pub fn hosts_to_capture(
    sink: &str,
    default_output: Option<&str>,
    processes: &impl ProcessTable,
) -> Vec<ProcessId> {
    if default_output == Some(sink) {
        processes.find(is_host)
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use telstar_core::MixerState;

    use super::*;
    use crate::capture_plan::{plan_captures, ProcessInfo, ProcessKey};

    const OWN: ProcessId = 900;

    struct Fake(Vec<ProcessInfo>);

    impl ProcessTable for Fake {
        fn get(&self, id: ProcessId) -> Option<ProcessInfo> {
            self.0.iter().find(|info| info.key.id == id).cloned()
        }

        fn find(&self, matches: impl Fn(&str) -> bool) -> Vec<ProcessId> {
            self.0.iter().filter(|it| matches(&it.executable)).map(|it| it.key.id).collect()
        }
    }

    fn processes() -> Fake {
        let rows = [
            (1, 0, "svchost.exe"),
            (2, 0, "explorer.exe"),
            (OWN, 2, "telstar.exe"),
            (10, 1, "taskhostw.exe"),
            (11, 1, "shellexperiencehost.exe"),
            (20, 2, "zen.exe"),
        ];
        Fake(
            rows.map(|(id, parent, executable)| ProcessInfo {
                key: ProcessKey { id, started_at: u64::from(id) },
                parent,
                executable: executable.into(),
            })
            .into(),
        )
    }

    #[test]
    fn both_hosts_are_one_source_and_programs_keep_their_names() {
        assert_eq!(source_name("taskhostw.exe"), SYSTEM_SOUNDS);
        assert_eq!(source_name("shellexperiencehost.exe"), SYSTEM_SOUNDS);
        assert_eq!(source_name("explorer.exe"), "explorer.exe");
    }

    #[test]
    fn the_default_route_sends_them_to_the_system_channel() {
        let state = MixerState::default();
        assert_eq!(state.channel_for(source_name("taskhostw.exe")), "system");
        assert_eq!(state.channel_for(source_name("zen.exe")), state.default_channel);
    }

    #[test]
    fn hosts_are_captured_once_each_even_without_or_with_a_session() {
        let hosts = hosts_to_capture("cable", Some("cable"), &processes());
        for sessions in [vec![0, 20], vec![0, 10, 11, 20]] {
            let ids: BTreeSet<_> = sessions.into_iter().chain(hosts.iter().copied()).collect();
            let plan = plan_captures(&ids, OWN, &processes());
            let captured: Vec<_> = plan.capture.iter().map(|info| info.key.id).collect();
            assert_eq!(captured, [10, 11, 20]);
            assert!(plan.unavailable.is_empty());
        }
    }

    #[test]
    fn sounds_that_already_reach_the_speakers_are_not_played_again() {
        assert!(hosts_to_capture("cable", Some("speakers"), &processes()).is_empty());
        assert!(hosts_to_capture("cable", None, &processes()).is_empty());
    }
}
