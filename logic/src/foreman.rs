//! The Foreman page's logic: preview and import of a pasted snapshot as a run, and the run's way
//! through building, checking, review and merge (TECHNICAL 1.1, 1.2). State keys: `run/count`,
//! `run/<n>`, `run/<n>/evidence/<revision>`, `run/<n>/review/<attempt>`.

use crate::evidence::{self, Evidence, Receipt, Review, Status, Verdict};
use crate::snapshot::{self, Problem, Snapshot};
use crate::store::Store;
use serde::{Deserialize, Serialize};

/// The states of a run (TECHNICAL 1.2); `Ready` is Ready for Alice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    #[default]
    Dispatched,
    Building,
    Checking,
    Reviewing,
    Ready,
    Merged,
    Abandoned,
}

/// An implementer or review attempt; JF1-2a and JF1-3a have only stand-ins. A review attempt
/// names the evidence revision it was started on; its confirmed review is its own key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attempt {
    pub number: u32,
    pub role: String,
    pub backend: String,
    #[serde(default)]
    pub evidence: Option<u32>,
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
    #[serde(default)]
    pub active_review: Option<u32>,
    #[serde(default)]
    pub merge: Option<Receipt>,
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
        active_review: None,
        merge: None,
    };
    save(store, n, &run);
    store.put("run/count", n.to_string().as_bytes());
    Ok(run)
}

/// The run with this id, if any.
pub fn run(store: &impl Store, id: &str) -> Option<Run> {
    find(store, id).ok().map(|(_, run)| run)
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
    if matches!(run.state, State::Abandoned | State::Merged) {
        return Err(problem(
            "terminal",
            format!("{id} is {:?}", run.state).to_lowercase(),
        ));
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
            evidence: None,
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

/// Records Alice's evidence at checking, reviewing or ready as the next revision, which puts the
/// run at checking with no active review. The identical active bundle changes nothing; after a
/// return to building there is no active bundle, so any evidence is new.
pub fn record_evidence(
    store: &mut impl Store,
    id: &str,
    step: u32,
    input: &evidence::Input,
) -> Result<Run, Problem> {
    act(store, id, step, |store, n, run| {
        in_state(
            run,
            &[State::Checking, State::Reviewing, State::Ready],
            "record evidence",
        )?;
        let first = load_evidence(store, n, 1).map(|e| e.observation);
        let mut new = evidence::check(input, &run.snapshot, first.as_ref())?;
        let active = run.active_evidence.and_then(|r| load_evidence(store, n, r));
        if active.is_some_and(|a| a.same(&new)) {
            return Ok(());
        }
        new.revision = run.evidence_count + 1;
        store.put(
            &format!("run/{n}/evidence/{}", new.revision),
            &serde_json::to_vec(&new).expect("evidence always encodes"),
        );
        run.evidence_count = new.revision;
        run.active_evidence = Some(new.revision);
        run.active_review = None;
        run.state = State::Checking;
        Ok(())
    })
}

/// The stand-in for the reviewer: a review attempt on the active, passing evidence revision, which
/// becomes the decision input and puts the run at reviewing. At reviewing or ready it supersedes
/// the older attempt, so readiness waits for its verdict.
pub fn stand_in_review(store: &mut impl Store, id: &str, step: u32) -> Result<Run, Problem> {
    act(store, id, step, |store, n, run| {
        in_state(
            run,
            &[State::Checking, State::Reviewing, State::Ready],
            "start a review",
        )?;
        let revision = passing(store, n, run)?.revision;
        let number = run.attempts.len() as u32 + 1;
        run.attempts.push(Attempt {
            number,
            role: "reviewer".into(),
            backend: "stand-in".into(),
            evidence: Some(revision),
        });
        run.active_review = Some(number);
        run.state = State::Reviewing;
        Ok(())
    })
}

/// Alice confirms the verdict and findings of the active review attempt, checked before anything
/// is stored. An approval of the passing active revision makes the run ready for Alice; a request
/// for changes returns it to building with no active attempt, evidence or review.
pub fn confirm_review(
    store: &mut impl Store,
    id: &str,
    step: u32,
    attempt: u32,
    review: &Review,
) -> Result<Run, Problem> {
    act(store, id, step, |store, n, run| {
        in_state(run, &[State::Reviewing], "confirm a review")?;
        if run.active_review != Some(attempt) {
            return Err(problem(
                "superseded",
                format!(
                    "Attempt #{attempt} is not the active review of {id}{}: its verdict cannot \
                     decide this run.",
                    run.active_review
                        .map(|a| format!(" (#{a} is)"))
                        .unwrap_or_default()
                ),
            ));
        }
        let revision = run.attempts[attempt as usize - 1].evidence;
        let current = passing(store, n, run)?;
        if revision != Some(current.revision) {
            return Err(problem(
                "superseded",
                format!("Attempt #{attempt} reviewed another evidence revision."),
            ));
        }
        evidence::check_review(review)?;
        store.put(
            &format!("run/{n}/review/{attempt}"),
            &serde_json::to_vec(review).expect("a review always encodes"),
        );
        match review.verdict {
            Verdict::Approve => run.state = State::Ready,
            Verdict::RequestChanges => {
                run.state = State::Building;
                run.active_attempt = None;
                run.active_evidence = None;
                run.active_review = None;
            }
        }
        Ok(())
    })
}

/// At ready for Alice: her receipt of the merge of the approved PR and head. The run is merged,
/// which is terminal.
pub fn record_merge(
    store: &mut impl Store,
    id: &str,
    step: u32,
    receipt: &Receipt,
) -> Result<Run, Problem> {
    act(store, id, step, |store, n, run| {
        in_state(run, &[State::Ready], "record a merge")?;
        let approved = passing(store, n, run)?;
        run.merge = Some(evidence::check_receipt(receipt, &run.snapshot, &approved)?);
        run.state = State::Merged;
        Ok(())
    })
}

/// The confirmed review of an attempt, if any.
pub fn review_of(store: &impl Store, run: &Run, attempt: u32) -> Option<Review> {
    let n = number(&run.id)?;
    serde_json::from_slice(&store.get(&format!("run/{n}/review/{attempt}"))?).ok()
}

/// The run's active evidence revision, when it is passing: what a review and a merge rest on.
fn passing(store: &dyn Store, n: u32, run: &Run) -> Result<Evidence, Problem> {
    let active = run
        .active_evidence
        .and_then(|r| load_evidence(store, n, r))
        .ok_or_else(|| {
            problem(
                "no-evidence",
                "Record the PR observation, its diff and the required checks first.",
            )
        })?;
    if active.status() != Status::Passing {
        return Err(problem(
            "not-passing",
            format!(
                "Evidence revision {} is not passing: {}",
                active.revision,
                active.reason().unwrap_or_default()
            ),
        ));
    }
    Ok(active)
}

/// The evidence revisions of a run, newest first.
pub fn evidence_of(store: &impl Store, run: &Run) -> Vec<Evidence> {
    let Some(n) = number(&run.id) else {
        return Vec::new();
    };
    (1..=run.evidence_count)
        .rev()
        .filter_map(|r| load_evidence(store, n, r))
        .collect()
}

/// Ends the run, which keeps its records. There is no live session to cancel before JF1-2b.
pub fn abandon(store: &mut impl Store, id: &str, step: u32) -> Result<Run, Problem> {
    act(store, id, step, |_, _, run| {
        run.state = State::Abandoned;
        Ok(())
    })
}

/// Why the run waits, when it does; `active` is its active evidence revision.
pub fn reason(run: &Run, active: Option<&Evidence>) -> Option<String> {
    match run.state {
        State::Dispatched if settled(run).is_err() => settled(run).err().map(|p| p.message),
        State::Dispatched if run.checkout.is_none() => Some(format!(
            "Confirm the dedicated checkout of {} at {} on branch {}.",
            run.snapshot.project, run.snapshot.base, run.snapshot.branch
        )),
        State::Building if run.active_attempt.is_none() => {
            Some("Start an implementer attempt.".into())
        }
        State::Checking => match active {
            None => Some("Record the PR observation, its diff and the required checks.".into()),
            Some(e) => e.reason().or_else(|| {
                Some(format!(
                    "Start the review of evidence revision {}.",
                    e.revision
                ))
            }),
        },
        State::Reviewing => Some(format!(
            "Read the response of review attempt #{}, then enter and confirm its verdict and \
             findings.",
            run.active_review.unwrap_or_default()
        )),
        State::Ready => active.map(|e| {
            let o = &e.observation;
            format!(
                "Ready for Alice: recheck head {} of PR #{} in the repository, merge it with a \
                 head-guarded action, then record the merge receipt.",
                o.head, o.number
            )
        }),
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

fn number(id: &str) -> Option<u32> {
    id.strip_prefix("run-")?.parse().ok()
}

fn find(store: &impl Store, id: &str) -> Result<(u32, Run), Problem> {
    number(id)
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

fn load_evidence(store: &(impl Store + ?Sized), n: u32, r: u32) -> Option<Evidence> {
    serde_json::from_slice(&store.get(&format!("run/{n}/evidence/{r}"))?).ok()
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
                backend: "stand-in".into(),
                evidence: None,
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
        assert_eq!(reason(&back, None).as_deref(), Some("Start an implementer attempt."));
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
        assert!(reason(run, None).unwrap().starts_with("Confirm the dedicated checkout of"));
        assert!(confirm_checkout(&mut store, "run-1", 0, "/c").is_ok());
    }

    fn at_checking(store: &mut Memory) -> String {
        let id = settled_run(store);
        confirm_checkout(store, &id, 0, "/c").unwrap();
        stand_in_attempt(store, &id, 1).unwrap();
        advance_to_checking(store, &id, 2).unwrap();
        id
    }

    fn input(head: char) -> evidence::Input {
        evidence::Input {
            observation: evidence::Observation {
                repository: "https://github.com/a/b".into(),
                number: 3,
                target: "main".into(),
                source_repository: "https://github.com/a/b".into(),
                source: "s".into(),
                head: head.to_string().repeat(40),
                observed_at: "t1".into(),
            },
            diff: "d".into(),
            checks: vec![evidence::Check {
                name: "gate".into(),
                outcome: Some(evidence::Outcome::Fail),
                reference: "r".into(),
                summary: "red".into(),
            }],
            no_required_checks: false,
        }
    }

    #[test]
    fn s173_2_ac2_ac3_revisions_are_numbered_kept_and_deduplicated() {
        let mut store = Memory::default();
        let id = at_checking(&mut store);
        let one = record_evidence(&mut store, &id, 3, &input('c')).unwrap();
        assert_eq!((one.state, one.step, one.active_evidence), (State::Checking, 4, Some(1)));
        assert_eq!(
            reason(&one, evidence_of(&store, &one).first()).as_deref(),
            Some("Check `gate` failed: red.")
        );
        let mut later = input('c');
        later.observation.observed_at = "t2".into();
        let same = record_evidence(&mut store, &id, 4, &later).unwrap();
        assert_eq!(same, one);
        assert_eq!(evidence_of(&store, &same).len(), 1);
        assert_eq!(evidence_of(&store, &same)[0].observation.observed_at, "t1");
        let two = record_evidence(&mut store, &id, 4, &input('d')).unwrap();
        assert_eq!((two.step, two.active_evidence), (5, Some(2)));
        let all = evidence_of(&store, &two);
        assert_eq!(all.iter().map(|e| e.revision).collect::<Vec<_>>(), vec![2, 1]);
        assert_eq!(all[1].observation.head, "c".repeat(40));
        // Back to building and checking: the identical bundle is a new revision.
        return_to_building(&mut store, &id, 5).unwrap();
        stand_in_attempt(&mut store, &id, 6).unwrap();
        advance_to_checking(&mut store, &id, 7).unwrap();
        let three = record_evidence(&mut store, &id, 8, &input('d')).unwrap();
        assert_eq!(three.active_evidence, Some(3));
        let mut changed = input('d');
        changed.observation.number = 4;
        let fixed = record_evidence(&mut store, &id, 9, &changed).unwrap_err();
        assert_eq!(fixed.code, "fixed");
        let done = abandon(&mut store, &id, 9).unwrap();
        assert_eq!(evidence_of(&store, &done).len(), 3);
    }

    #[test]
    fn s173_2_ac4_evidence_only_at_checking_and_at_the_current_step() {
        let mut store = Memory::default();
        let id = settled_run(&mut store);
        assert_eq!(
            record_evidence(&mut store, &id, 0, &input('c')).unwrap_err().code,
            "wrong-state"
        );
        let id = at_checking(&mut store);
        let mut bad = input('c');
        bad.observation.head = "c".repeat(7);
        assert_eq!(
            record_evidence(&mut store, &id, 3, &bad).unwrap_err().code,
            "invalid-field"
        );
        let run = &runs(&store)[0];
        assert_eq!((run.step, run.evidence_count), (3, 0));
        record_evidence(&mut store, &id, 3, &input('c')).unwrap();
        assert_eq!(
            record_evidence(&mut store, &id, 3, &input('d')).unwrap_err().code,
            "stale"
        );
        let run = &runs(&store)[0];
        assert_eq!(evidence_of(&store, run)[0].observation.head, "c".repeat(40));
    }

    fn passing_input(head: char) -> evidence::Input {
        let mut i = input(head);
        i.checks[0].outcome = Some(evidence::Outcome::Pass);
        i.checks[0].summary = "green".into();
        i
    }

    /// A run at reviewing on passing revision 1, its review attempt #2, at step 5.
    fn at_reviewing(store: &mut Memory) -> String {
        let id = at_checking(store);
        record_evidence(store, &id, 3, &passing_input('c')).unwrap();
        stand_in_review(store, &id, 4).unwrap();
        id
    }

    fn approve() -> Review {
        Review {
            verdict: Verdict::Approve,
            findings: vec![],
        }
    }

    fn changes() -> Review {
        Review {
            verdict: Verdict::RequestChanges,
            findings: vec![evidence::Finding {
                location: Some("ui/foreman.js:12".into()),
                reason: "Wrong label.".into(),
            }],
        }
    }

    #[test]
    fn s174_1_ac1_a_review_starts_only_on_passing_active_evidence() {
        let mut store = Memory::default();
        let id = at_checking(&mut store);
        assert_eq!(stand_in_review(&mut store, &id, 3).unwrap_err().code, "no-evidence");
        record_evidence(&mut store, &id, 3, &input('c')).unwrap();
        let failing = stand_in_review(&mut store, &id, 4).unwrap_err();
        assert_eq!(
            (failing.code.as_str(), failing.message.as_str()),
            ("not-passing", "Evidence revision 1 is not passing: Check `gate` failed: red.")
        );
        let run = record_evidence(&mut store, &id, 4, &passing_input('c')).unwrap();
        assert_eq!(
            reason(&run, evidence_of(&store, &run).first()).as_deref(),
            Some("Start the review of evidence revision 2.")
        );
        let run = stand_in_review(&mut store, &id, 5).unwrap();
        assert_eq!((run.state, run.active_review, run.step), (State::Reviewing, Some(2), 6));
        assert_eq!(
            run.attempts[1],
            Attempt {
                number: 2,
                role: "reviewer".into(),
                backend: "stand-in".into(),
                evidence: Some(2),
            }
        );
        assert_eq!(run.active_attempt, Some(1));
        let fresh = settled_run(&mut store);
        assert_eq!(stand_in_review(&mut store, &fresh, 0).unwrap_err().code, "wrong-state");
    }

    #[test]
    fn s174_1_ac2_an_approval_makes_the_run_ready() {
        let mut store = Memory::default();
        let id = at_reviewing(&mut store);
        let wrong = confirm_review(&mut store, &id, 5, 1, &approve()).unwrap_err();
        assert_eq!(wrong.code, "superseded");
        assert_eq!(
            wrong.message,
            "Attempt #1 is not the active review of run-1 (#2 is): its verdict cannot decide this run."
        );
        let run = confirm_review(&mut store, &id, 5, 2, &approve()).unwrap();
        assert_eq!((run.state, run.step, run.active_review), (State::Ready, 6, Some(2)));
        assert_eq!(review_of(&store, &run, 2), Some(approve()));
        assert!(reason(&run, evidence_of(&store, &run).first())
            .unwrap()
            .starts_with(&format!("Ready for Alice: recheck head {} of PR #3", "c".repeat(40))));
        assert_eq!(
            confirm_review(&mut store, &id, 6, 2, &approve()).unwrap_err().code,
            "wrong-state"
        );
    }

    #[test]
    fn s174_1_ac2_a_request_for_changes_returns_to_building() {
        let mut store = Memory::default();
        let id = at_reviewing(&mut store);
        let run = confirm_review(&mut store, &id, 5, 2, &changes()).unwrap();
        assert_eq!(run.state, State::Building);
        assert_eq!(
            (run.active_attempt, run.active_evidence, run.active_review),
            (None, None, None)
        );
        assert_eq!(review_of(&store, &run, 2), Some(changes()));
        stand_in_attempt(&mut store, &id, 6).unwrap();
        advance_to_checking(&mut store, &id, 7).unwrap();
        let next = record_evidence(&mut store, &id, 8, &passing_input('c')).unwrap();
        assert_eq!(next.active_evidence, Some(2));
        assert_eq!(evidence_of(&store, &next).len(), 2);
        assert_eq!(next.attempts[1].evidence, Some(1));
        assert_eq!(review_of(&store, &next, 2), Some(changes()));
    }

    #[test]
    fn s174_1_ac3_ac6_a_bad_review_stores_nothing() {
        let mut store = Memory::default();
        let id = at_reviewing(&mut store);
        let empty = Review {
            verdict: Verdict::RequestChanges,
            findings: vec![],
        };
        assert_eq!(
            confirm_review(&mut store, &id, 5, 2, &empty).unwrap_err().code,
            "invalid-field"
        );
        let run = runs(&store).remove(0);
        assert_eq!((run.state, run.step), (State::Reviewing, 5));
        assert_eq!(review_of(&store, &run, 2), None);
    }

    #[test]
    fn s174_1_ac4_a_changed_observation_goes_back_to_checking() {
        let mut store = Memory::default();
        let id = at_reviewing(&mut store);
        let same = record_evidence(&mut store, &id, 5, &passing_input('c')).unwrap();
        assert_eq!((same.state, same.step), (State::Reviewing, 5));
        let back = record_evidence(&mut store, &id, 5, &passing_input('d')).unwrap();
        assert_eq!((back.state, back.active_review, back.active_evidence), (State::Checking, None, Some(2)));
        // The stopped attempt keeps its revision and can no longer be confirmed.
        assert_eq!(back.attempts[1].evidence, Some(1));
        assert_eq!(
            confirm_review(&mut store, &id, 6, 2, &approve()).unwrap_err().code,
            "wrong-state"
        );
        // From ready too.
        stand_in_review(&mut store, &id, 6).unwrap();
        confirm_review(&mut store, &id, 7, 3, &approve()).unwrap();
        let back = record_evidence(&mut store, &id, 8, &passing_input('e')).unwrap();
        assert_eq!((back.state, back.active_review), (State::Checking, None));
    }

    #[test]
    fn s174_1_ac1_a_fresh_review_supersedes_and_removes_readiness() {
        let mut store = Memory::default();
        let id = at_reviewing(&mut store);
        let again = stand_in_review(&mut store, &id, 5).unwrap();
        assert_eq!((again.state, again.active_review), (State::Reviewing, Some(3)));
        assert_eq!(
            confirm_review(&mut store, &id, 6, 2, &approve()).unwrap_err().code,
            "superseded"
        );
        confirm_review(&mut store, &id, 6, 3, &approve()).unwrap();
        let fresh = stand_in_review(&mut store, &id, 7).unwrap();
        assert_eq!((fresh.state, fresh.active_review), (State::Reviewing, Some(4)));
        // A stale page action cannot restore readiness.
        assert_eq!(
            confirm_review(&mut store, &id, 7, 4, &approve()).unwrap_err().code,
            "stale"
        );
        assert_eq!(runs(&store)[0].state, State::Reviewing);
        assert_eq!(review_of(&store, &fresh, 3), Some(approve()));
    }

    fn receipt() -> Receipt {
        Receipt {
            repository: "https://github.com/A/B".into(),
            number: 3,
            approved_head: "C".repeat(40),
            merge_commit: "f".repeat(40),
            observed_at: "t9".into(),
        }
    }

    #[test]
    fn s174_2_ac1_ac2_the_receipt_of_the_approved_head_makes_the_run_merged() {
        let mut store = Memory::default();
        let id = at_reviewing(&mut store);
        assert_eq!(
            record_merge(&mut store, &id, 5, &receipt()).unwrap_err().code,
            "wrong-state"
        );
        confirm_review(&mut store, &id, 5, 2, &approve()).unwrap();
        let mut other = receipt();
        other.approved_head = "d".repeat(40);
        let refused = record_merge(&mut store, &id, 6, &other).unwrap_err();
        assert_eq!(refused.code, "invalid-field");
        assert!(refused.message.starts_with("`approved-head` must be the head approved at evidence revision 1"));
        let mut other = receipt();
        other.number = 4;
        assert_eq!(
            record_merge(&mut store, &id, 6, &other).unwrap_err().message,
            "`number` must be the approved PR, #3"
        );
        assert_eq!(runs(&store)[0].state, State::Ready);
        let run = record_merge(&mut store, &id, 6, &receipt()).unwrap();
        assert_eq!(run.state, State::Merged);
        let merge = run.merge.clone().unwrap();
        assert_eq!(merge.repository, "https://github.com/a/b");
        assert_eq!((merge.approved_head, merge.merge_commit), ("c".repeat(40), "f".repeat(40)));
        for code in [
            abandon(&mut store, &id, 7).unwrap_err(),
            record_merge(&mut store, &id, 7, &receipt()).unwrap_err(),
            stand_in_review(&mut store, &id, 7).unwrap_err(),
        ] {
            assert_eq!((code.code.as_str(), code.message.as_str()), ("terminal", "run-1 is merged"));
        }
        assert_eq!(runs(&store)[0], run);
    }
}
