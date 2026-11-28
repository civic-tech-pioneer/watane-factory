//! The Foreman page's logic: preview and import of a pasted snapshot as a run, and the run's way
//! through building and checking (TECHNICAL 1.1, 1.2). State keys: `run/count`, `run/<n>`.

use crate::snapshot::{self, Problem, Snapshot};
use crate::store::Store;
use serde::{Deserialize, Serialize};

/// The states of a run that JF1-2a reaches (TECHNICAL 1.2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    #[default]
    Dispatched,
    Building,
    Checking,
    Abandoned,
}

/// An implementer attempt; JF1-2a has only the stand-in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attempt {
    pub number: u32,
    pub role: String,
    pub backend: String,
}

/// A run: its own id, its immutable copy of the snapshot and of the pasted text, and its records.
/// A JF1-1 record has only the first three fields; the others default (Dispatched, step 0).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    pub id: String,
    pub snapshot: Snapshot,
    pub text: String,
    #[serde(default)]
    pub state: State,
    #[serde(default)]
    pub step: u32,
    #[serde(default)]
    pub checkout: Option<String>,
    #[serde(default)]
    pub attempts: Vec<Attempt>,
    #[serde(default)]
    pub active_attempt: Option<u32>,
    #[serde(default)]
    pub evidence_count: u32,
    #[serde(default)]
    pub active_evidence: Option<u32>,
}

/// The longest checkout path, in bytes.
pub const PATH_LIMIT: usize = 4096;

fn problem(code: &str, message: impl Into<String>) -> Problem {
    Problem {
        code: code.into(),
        message: message.into(),
    }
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
        state: State::Dispatched,
        step: 0,
        checkout: None,
        attempts: Vec::new(),
        active_attempt: None,
        evidence_count: 0,
        active_evidence: None,
    };
    save(store, n, &run);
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
/// because the session comes with JF1-2b.
pub fn start_implementer(store: &impl Store, id: &str) -> Result<(), Problem> {
    let (_, run) = find(store, id)?;
    settled(&run)?;
    Err(problem(
        "not-yet",
        "Starting an implementer session is not available yet (slice JF1-2b).",
    ))
}

/// Runs an action on a run: it exists, the page showed its current step, it is not terminal.
/// `f` changes the run or refuses; a changed run is saved one step on, an unchanged one is not
/// saved. A refusal stores nothing.
pub fn act(
    store: &mut impl Store,
    id: &str,
    step: u32,
    f: impl FnOnce(&mut dyn Store, u32, &mut Run) -> Result<(), Problem>,
) -> Result<Run, Problem> {
    let (n, mut run) = find(store, id)?;
    if step != run.step {
        return Err(problem(
            "stale",
            format!(
                "This page showed {id} at step {step}; it is now at step {}. Reload and try again.",
                run.step
            ),
        ));
    }
    if run.state == State::Abandoned {
        return Err(problem("terminal", format!("{id} is abandoned")));
    }
    let before = run.clone();
    f(store, n, &mut run)?;
    if run != before {
        run.step += 1;
        save(store, n, &run);
    }
    Ok(run)
}

/// Alice confirms her dedicated checkout, while the run is dispatched.
pub fn confirm_checkout(
    store: &mut impl Store,
    id: &str,
    step: u32,
    path: &str,
) -> Result<Run, Problem> {
    act(store, id, step, |_, _, run| {
        in_state(run, &[State::Dispatched], "confirm the checkout")?;
        check_path(path)?;
        run.checkout = Some(path.into());
        Ok(())
    })
}

/// The stand-in for the implementer: a usable attempt at once, which puts the run at building.
pub fn stand_in_attempt(store: &mut impl Store, id: &str, step: u32) -> Result<Run, Problem> {
    act(store, id, step, |_, _, run| {
        in_state(
            run,
            &[State::Dispatched, State::Building],
            "start an implementer attempt",
        )?;
        settled(run)?;
        if run.checkout.is_none() {
            return Err(problem(
                "no-checkout",
                "Confirm the dedicated checkout before an implementer attempt.",
            ));
        }
        let number = run.attempts.len() as u32 + 1;
        run.attempts.push(Attempt {
            number,
            role: "implementer".into(),
            backend: "stand-in".into(),
        });
        run.active_attempt = Some(number);
        run.state = State::Building;
        Ok(())
    })
}

pub fn advance_to_checking(store: &mut impl Store, id: &str, step: u32) -> Result<Run, Problem> {
    act(store, id, step, |_, _, run| {
        in_state(run, &[State::Building], "advance to checking")?;
        if run.active_attempt.is_none() {
            return Err(problem(
                "no-attempt",
                "Start an implementer attempt before advancing to checking.",
            ));
        }
        run.state = State::Checking;
        Ok(())
    })
}

/// Back to building: the next attempt and the next observation start afresh.
pub fn return_to_building(store: &mut impl Store, id: &str, step: u32) -> Result<Run, Problem> {
    act(store, id, step, |_, _, run| {
        in_state(run, &[State::Checking], "return to building")?;
        run.state = State::Building;
        run.active_attempt = None;
        run.active_evidence = None;
        Ok(())
    })
}

/// Ends the run, which keeps its records. There is no live session to cancel in JF1-2a.
pub fn abandon(store: &mut impl Store, id: &str, step: u32) -> Result<Run, Problem> {
    act(store, id, step, |_, _, run| {
        run.state = State::Abandoned;
        Ok(())
    })
}

/// Why the run waits, when it does.
pub fn reason(run: &Run) -> Option<String> {
    match run.state {
        State::Dispatched if settled(run).is_err() => settled(run).err().map(|p| p.message),
        State::Dispatched if run.checkout.is_none() => Some(format!(
            "Confirm the dedicated checkout of {} at {} on branch {}.",
            run.snapshot.project, run.snapshot.base, run.snapshot.branch
        )),
        State::Building if run.active_attempt.is_none() => {
            Some("Start an implementer attempt.".into())
        }
        _ => None,
    }
}

fn in_state(run: &Run, allowed: &[State], what: &str) -> Result<(), Problem> {
    if allowed.contains(&run.state) {
        Ok(())
    } else {
        Err(problem(
            "wrong-state",
            format!("{} is {:?}: it cannot {what}", run.id, run.state).to_lowercase(),
        ))
    }
}

/// Refused while a decision is open, with the words of TECHNICAL 1.1.
fn settled(run: &Run) -> Result<(), Problem> {
    let message = match run.snapshot.open_decisions() {
        0 => return Ok(()),
        1 => "1 decision is open".to_string(),
        n => format!("{n} decisions are open"),
    };
    Err(problem(
        "open-decisions",
        format!(
            "The implementer cannot start: {message}. Settle every decision in Planning, then \
             dispatch and import a new snapshot, and abandon this run."
        ),
    ))
}

/// An absolute path: `/` first, no control character, no empty, `.` or `..` segment (one
/// trailing `/` allowed), at most 4096 bytes.
fn check_path(path: &str) -> Result<(), Problem> {
    let bad = |why: &str| Err(problem("invalid-field", format!("`path` {why}")));
    if path.len() > PATH_LIMIT {
        return bad("is longer than 4096 bytes");
    }
    let Some(rest) = path.strip_prefix('/') else {
        return bad("must be an absolute path (starting with /)");
    };
    if path.chars().any(char::is_control) {
        return bad("must not hold control characters");
    }
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    if rest.is_empty() {
        return bad("must name a folder, not /");
    }
    if rest.split('/').any(|s| s.is_empty() || s == "." || s == "..") {
        return bad("must not hold an empty, . or .. segment");
    }
    Ok(())
}

fn find(store: &impl Store, id: &str) -> Result<(u32, Run), Problem> {
    id.strip_prefix("run-")
        .and_then(|n| n.parse().ok())
        .and_then(|n| Some((n, load(store, n)?)))
        .ok_or_else(|| problem("no-run", format!("there is no run {id}")))
}

fn save(store: &mut impl Store, n: u32, run: &Run) {
    store.put(
        &format!("run/{n}"),
        &serde_json::to_vec(run).expect("a run always encodes"),
    );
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

    fn settled_run(store: &mut Memory) -> String {
        import(store, &text(r#"[{"status":"settled","text":"a"}]"#))
            .unwrap()
            .id
    }

    #[test]
    fn s173_1_ac1_checkout_is_an_absolute_path_while_dispatched() {
        let mut store = Memory::default();
        let id = settled_run(&mut store);
        for bad in ["", "rel/x", "/", "//", "/a//b", "/a/./b", "/a/../b", "/a/\tb", "~/x"] {
            assert_eq!(
                confirm_checkout(&mut store, &id, 0, bad).unwrap_err().code,
                "invalid-field",
                "{bad:?}"
            );
        }
        let long = format!("/{}", "a".repeat(PATH_LIMIT));
        assert_eq!(
            confirm_checkout(&mut store, &id, 0, &long).unwrap_err().code,
            "invalid-field"
        );
        assert_eq!(runs(&store)[0].step, 0);
        let run = confirm_checkout(&mut store, &id, 0, "/Users/alice/src/b/").unwrap();
        assert_eq!((run.step, run.checkout.as_deref()), (1, Some("/Users/alice/src/b/")));
        let again = confirm_checkout(&mut store, &id, 1, "/Users/alice/src/b/").unwrap();
        assert_eq!(again.step, 1);
        let other = confirm_checkout(&mut store, &id, 1, "/Users/alice/other").unwrap();
        assert_eq!(other.step, 2);
        assert_eq!(runs(&store)[0], other);
        assert!(!runs(&store)[0].text.contains("/Users/alice"));
        stand_in_attempt(&mut store, &id, 2).unwrap();
        assert_eq!(
            confirm_checkout(&mut store, &id, 3, "/x").unwrap_err().code,
            "wrong-state"
        );
    }

    #[test]
    fn s173_1_ac2_the_stand_in_needs_settled_decisions_and_a_checkout() {
        let mut store = Memory::default();
        let open = import(&mut store, &text(r#"[{"status":"open","text":"a"}]"#))
            .unwrap()
            .id;
        confirm_checkout(&mut store, &open, 0, "/c").unwrap();
        let refused = stand_in_attempt(&mut store, &open, 1).unwrap_err();
        assert_eq!(refused, start_implementer(&store, &open).unwrap_err());
        let id = settled_run(&mut store);
        assert_eq!(
            stand_in_attempt(&mut store, &id, 0).unwrap_err().code,
            "no-checkout"
        );
        confirm_checkout(&mut store, &id, 0, "/c").unwrap();
        let run = stand_in_attempt(&mut store, &id, 1).unwrap();
        assert_eq!(run.state, State::Building);
        assert_eq!(
            run.attempts,
            vec![Attempt {
                number: 1,
                role: "implementer".into(),
                backend: "stand-in".into()
            }]
        );
        let retry = stand_in_attempt(&mut store, &id, 2).unwrap();
        assert_eq!((retry.attempts.len(), retry.active_attempt), (2, Some(2)));
        advance_to_checking(&mut store, &id, 3).unwrap();
        assert_eq!(
            stand_in_attempt(&mut store, &id, 4).unwrap_err().code,
            "wrong-state"
        );
    }

    #[test]
    fn s173_1_ac3_advance_return_and_abandon() {
        let mut store = Memory::default();
        let id = settled_run(&mut store);
        assert_eq!(
            advance_to_checking(&mut store, &id, 0).unwrap_err().code,
            "wrong-state"
        );
        assert_eq!(
            return_to_building(&mut store, &id, 0).unwrap_err().code,
            "wrong-state"
        );
        confirm_checkout(&mut store, &id, 0, "/c").unwrap();
        stand_in_attempt(&mut store, &id, 1).unwrap();
        let checking = advance_to_checking(&mut store, &id, 2).unwrap();
        assert_eq!(checking.state, State::Checking);
        let back = return_to_building(&mut store, &id, 3).unwrap();
        assert_eq!((back.state, back.active_attempt), (State::Building, None));
        assert_eq!(reason(&back).as_deref(), Some("Start an implementer attempt."));
        assert_eq!(
            advance_to_checking(&mut store, &id, 4).unwrap_err().code,
            "no-attempt"
        );
        let done = abandon(&mut store, &id, 4).unwrap();
        assert_eq!((done.state, done.attempts.len()), (State::Abandoned, 1));
        for code in [
            abandon(&mut store, &id, 5).unwrap_err().code,
            stand_in_attempt(&mut store, &id, 5).unwrap_err().code,
            confirm_checkout(&mut store, &id, 5, "/c").unwrap_err().code,
        ] {
            assert_eq!(code, "terminal");
        }
        assert_eq!(runs(&store)[0], done);
        let fresh = settled_run(&mut store);
        assert_eq!(abandon(&mut store, &fresh, 0).unwrap().state, State::Abandoned);
    }

    #[test]
    fn s173_1_ac4_a_stale_step_is_refused_and_the_latest_record_kept() {
        let mut store = Memory::default();
        let id = settled_run(&mut store);
        confirm_checkout(&mut store, &id, 0, "/c").unwrap();
        let stale = confirm_checkout(&mut store, &id, 0, "/d").unwrap_err();
        assert_eq!(stale.code, "stale");
        assert_eq!(
            stale.message,
            "This page showed run-1 at step 0; it is now at step 1. Reload and try again."
        );
        assert_eq!(abandon(&mut store, &id, 0).unwrap_err().code, "stale");
        assert_eq!(runs(&store)[0].checkout.as_deref(), Some("/c"));
        assert_eq!(abandon(&mut store, "run-9", 0).unwrap_err().code, "no-run");
    }

    #[test]
    fn s173_1_ac5_a_jf1_1_record_loads_as_dispatched_at_step_0() {
        let mut store = Memory::default();
        let old = serde_json::json!({
            "id": "run-1",
            "snapshot": snapshot::parse(&text("[]")).unwrap(),
            "text": text("[]"),
        });
        store.put("run/1", old.to_string().as_bytes());
        store.put("run/count", b"1");
        let run = &runs(&store)[0];
        assert_eq!((run.state, run.step, run.checkout.clone()), (State::Dispatched, 0, None));
        assert!(reason(run).unwrap().starts_with("Confirm the dedicated checkout of"));
        assert!(confirm_checkout(&mut store, "run-1", 0, "/c").is_ok());
    }
}
