//! Escolhe quais processos capturar.
//!
//! O Windows só sabe capturar um processo **com toda a descendência**, então capturar pai e filho
//! duplicaria o som, e capturar um ancestral deste motor criaria uma realimentação.

use std::collections::BTreeSet;

pub type ProcessId = u32;

/// O Windows reaproveita números de processo; o instante de criação desfaz a ambiguidade.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProcessKey {
    pub id: ProcessId,
    /// Zero quando o Windows não deixa consultar.
    pub started_at: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcessInfo {
    pub key: ProcessKey,
    pub parent: ProcessId,
    /// Nome do executável, em minúsculas.
    pub executable: String,
}

/// Processos vivos no momento da consulta.
pub trait ProcessTable {
    fn get(&self, id: ProcessId) -> Option<ProcessInfo>;

    /// Processos do usuário atual cujo executável atende à condição.
    fn find(&self, matches: impl Fn(&str) -> bool) -> Vec<ProcessId>;
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct CapturePlan {
    pub capture: Vec<ProcessInfo>,
    /// Têm sessão de som, mas não dá para capturá-los sem levar junto outro programa.
    pub unavailable: Vec<ProcessInfo>,
}

/// Regras, para cada processo com sessão:
/// - ancestral deste motor: impossível;
/// - ancestral de outro **programa** com sessão: fica de fora, para o outro manter canal próprio;
/// - descendente de um processo capturado do mesmo programa: já vem junto.
pub fn plan_captures(
    sessions: &BTreeSet<ProcessId>,
    own_id: ProcessId,
    table: &impl ProcessTable,
) -> CapturePlan {
    let candidates: Vec<Candidate> = sessions
        .iter()
        .filter(|id| **id != 0 && **id != own_id)
        .filter_map(|id| table.get(*id))
        .map(|info| Candidate { ancestors: ancestors(&info, table), info })
        .collect();
    let own_ancestors = table.get(own_id).map_or_else(Vec::new, |own| ancestors(&own, table));

    let is_blocked = |info: &ProcessInfo| {
        own_ancestors.contains(&info.key)
            || candidates.iter().any(|other| {
                other.info.executable != info.executable && other.ancestors.contains(&info.key)
            })
    };
    let (blocked, free): (Vec<_>, Vec<_>) =
        candidates.iter().partition(|candidate| is_blocked(&candidate.info));
    let is_covered = |candidate: &Candidate| {
        free.iter().any(|other| candidate.ancestors.contains(&other.info.key))
    };
    CapturePlan {
        capture: free.iter().filter(|it| !is_covered(it)).map(|it| it.info.clone()).collect(),
        unavailable: blocked.into_iter().map(|it| it.info.clone()).collect(),
    }
}

struct Candidate {
    info: ProcessInfo,
    ancestors: Vec<ProcessKey>,
}

fn ancestors(process: &ProcessInfo, table: &impl ProcessTable) -> Vec<ProcessKey> {
    let mut found = Vec::new();
    let mut child = process.clone();
    while let Some(parent) = table.get(child.parent) {
        // Pai mais novo que o filho é outro processo que herdou o número.
        let is_reused = parent.key.started_at > child.key.started_at && child.key.started_at != 0;
        let is_cycle = parent.key == process.key || found.contains(&parent.key);
        if child.parent == 0 || is_reused || is_cycle {
            break;
        }
        found.push(parent.key);
        child = parent;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// (id, pai, criado em, executável)
    fn table(rows: &[(u32, u32, u64, &str)]) -> Fake {
        let own = (OWN, 1, 50, "telstar.exe");
        let shell = (1, 0, 1, "explorer.exe");
        let info = |&(id, parent, started_at, executable): &(u32, u32, u64, &str)| ProcessInfo {
            key: ProcessKey { id, started_at },
            parent,
            executable: executable.into(),
        };
        Fake([own, shell].iter().chain(rows).map(info).collect())
    }

    fn plan(rows: &[(u32, u32, u64, &str)], sessions: &[u32]) -> (Vec<u32>, Vec<u32>) {
        let sessions = sessions.iter().copied().collect();
        let plan = plan_captures(&sessions, OWN, &table(rows));
        let ids = |list: Vec<ProcessInfo>| list.iter().map(|info| info.key.id).collect();
        (ids(plan.capture), ids(plan.unavailable))
    }

    #[test]
    fn unrelated_programs_are_captured_and_dead_ones_ignored() {
        let rows = [(10, 1, 10, "game.exe"), (20, 1, 10, "zen.exe")];
        assert_eq!(plan(&rows, &[0, OWN, 10, 20, 77]), (vec![10, 20], vec![]));
    }

    #[test]
    fn a_child_of_the_same_program_comes_with_its_ancestor() {
        let rows = [(10, 1, 10, "zen.exe"), (11, 10, 11, "helper.exe"), (12, 11, 12, "zen.exe")];
        assert_eq!(plan(&rows, &[10, 12]), (vec![10], vec![]));
    }

    #[test]
    fn a_game_keeps_its_own_channel_over_its_launcher() {
        let rows =
            [(10, 1, 10, "launcher.exe"), (11, 10, 11, "launcher.exe"), (12, 10, 12, "game.exe")];
        assert_eq!(plan(&rows, &[10, 11, 12]), (vec![11, 12], vec![10]));
    }

    #[test]
    fn an_ancestor_of_the_engine_is_never_captured() {
        assert_eq!(plan(&[], &[1]), (vec![], vec![1]));
    }

    #[test]
    fn a_reused_parent_number_is_not_an_ancestor() {
        let rows = [(10, 1, 30, "zen.exe"), (11, 10, 20, "zen.exe")];
        assert_eq!(plan(&rows, &[10, 11]), (vec![10, 11], vec![]));
    }

    #[test]
    fn a_parent_cycle_ends() {
        let rows = [(10, 11, 0, "a.exe"), (11, 10, 0, "a.exe")];
        let (captured, unavailable) = plan(&rows, &[10]);
        assert_eq!((captured, unavailable), (vec![10], vec![]));
    }
}
