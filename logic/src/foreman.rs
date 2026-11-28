//! The Foreman page's logic: preview and import of a pasted snapshot as a run, and the refusal
//! of the implementer start (TECHNICAL 1.1, 1.2). State keys: `run/count`, `run/<n>`.

use crate::snapshot::{self, Problem, Snapshot};
use crate::store::Store;
use serde::{Deserialize, Serialize};

/// A run: its own id, its immutable copy of the snapshot and of the pasted text. JF1-1 has only
/// the state Dispatched.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    pub id: String,
    pub snapshot: Snapshot,
    pub text: String,
}

pub fn preview(text: &str) -> Result<Snapshot, Problem> {
    snapshot::parse(text)
}

/// Parses the text again and stores it as a new run, `run-<n>`, n never reused.
pub fn import(store: &mut impl Store, text: &str) -> Result<Run, Problem> {
    let snapshot = snapshot::parse(text)?;
    let n = count(store) + 1;
    let run = Run {
        id: format!("run-{n}"),
        snapshot,
        text: text.into(),
    };
    store.put(
        &format!("run/{n}"),
        &serde_json::to_vec(&run).expect("a run always encodes"),
    );
    store.put("run/count", n.to_string().as_bytes());
    Ok(run)
}

/// Every run, newest first.
pub fn runs(store: &impl Store) -> Vec<Run> {
    (1..=count(store))
        .rev()
        .filter_map(|n| load(store, n))
        .collect()
}

/// Refuses the start: while a decision is open, with the words of TECHNICAL 1.1; otherwise
/// because the start comes with JF1-2.
pub fn start_implementer(store: &impl Store, id: &str) -> Result<(), Problem> {
    let run = id
        .strip_prefix("run-")
        .and_then(|n| n.parse().ok())
        .and_then(|n| load(store, n))
        .ok_or_else(|| Problem {
            code: "no-run".into(),
            message: format!("there is no run {id}"),
        })?;
    let open = run.snapshot.open_decisions();
    let message = match open {
        0 => {
            return Err(Problem {
                code: "not-yet".into(),
                message: "Starting an implementer is not available yet (slice JF1-2).".into(),
            });
        }
        1 => "1 decision is open".to_string(),
        n => format!("{n} decisions are open"),
    };
    Err(Problem {
        code: "open-decisions".into(),
        message: format!(
            "The implementer cannot start: {message}. Settle every decision in Planning, then \
             dispatch and import a new snapshot, and abandon this run."
        ),
    })
}

fn load(store: &impl Store, n: u32) -> Option<Run> {
    serde_json::from_slice(&store.get(&format!("run/{n}"))?).ok()
}

fn count(store: &impl Store) -> u32 {
    crate::store::number(store, "run/count")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Memory;

    fn text(decisions: &str) -> String {
        format!(
            r#"{{"version":1,"project":"https://github.com/a/b","slice":"S1","plan_revision":"{a}",
            "base":"{a}","branch":"s","scope":"x","acceptance":["y"],"decisions":{decisions}}}"#,
            a = "a".repeat(40)
        )
    }

    #[test]
    fn ac1_preview_stores_nothing() {
        let store = Memory::default();
        assert_eq!(preview(&text("[]")).unwrap().slice, "S1");
        assert_eq!(preview("{").unwrap_err().code, "malformed");
        assert!(store.is_empty());
    }

    #[test]
    fn ac2_a_bad_import_creates_no_run() {
        let mut store = Memory::default();
        assert_eq!(
            import(&mut store, "{\"version\":2}").unwrap_err().code,
            "unsupported-version"
        );
        assert!(runs(&store).is_empty());
    }

    #[test]
    fn ac2_ac3_each_import_is_a_new_run_newest_first() {
        let mut store = Memory::default();
        let first = import(&mut store, &text("[]")).unwrap();
        let second = import(&mut store, &text("[]")).unwrap();
        assert_eq!((first.id.as_str(), second.id.as_str()), ("run-1", "run-2"));
        let all = runs(&store);
        assert_eq!(
            all.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
            vec!["run-2", "run-1"]
        );
        assert_eq!(all[1], first);
        assert_eq!(all[1].text, text("[]"));
    }

    #[test]
    fn ac4_the_start_is_refused_with_open_decisions_and_otherwise_not_yet() {
        let mut store = Memory::default();
        import(
            &mut store,
            &text(r#"[{"status":"open","text":"a"},{"status":"settled","text":"b"}]"#),
        )
        .unwrap();
        import(
            &mut store,
            &text(r#"[{"status":"open","text":"a"},{"status":"open","text":"b"}]"#),
        )
        .unwrap();
        import(&mut store, &text("[]")).unwrap();
        let one = start_implementer(&store, "run-1").unwrap_err();
        assert_eq!(one.code, "open-decisions");
        assert_eq!(
            one.message,
            "The implementer cannot start: 1 decision is open. Settle every decision in Planning, \
             then dispatch and import a new snapshot, and abandon this run."
        );
        assert!(
            start_implementer(&store, "run-2")
                .unwrap_err()
                .message
                .contains("2 decisions are open")
        );
        assert_eq!(
            start_implementer(&store, "run-3").unwrap_err().code,
            "not-yet"
        );
        assert_eq!(
            start_implementer(&store, "run-9").unwrap_err().code,
            "no-run"
        );
        assert_eq!(start_implementer(&store, "x").unwrap_err().code, "no-run");
    }
}
