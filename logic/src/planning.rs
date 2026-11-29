//! The Planning page's logic: the draft, the exported snapshots and the results Alice records for
//! them (TECHNICAL 1.1, 1.2). State keys: `draft`, `dispatch/count`, `dispatch/<number>`,
//! `dispatch/<number>/result`.

use crate::evidence::Receipt;
use crate::foreman::{self, State};
use crate::snapshot::{self, Problem, Snapshot};
use crate::store::Store;
use serde::{Deserialize, Serialize};

/// One exported snapshot, and its result once Alice recorded it.
#[derive(Debug, PartialEq, Eq)]
pub struct Dispatch {
    pub number: u32,
    pub text: String,
    pub result: Option<SliceResult>,
}

/// The merged run Alice recorded for a dispatched snapshot, with a copy of its receipt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SliceResult {
    pub run: String,
    pub receipt: Receipt,
}

/// The saved draft, or an empty one.
pub fn draft(store: &impl Store) -> Snapshot {
    store
        .get("draft")
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_else(Snapshot::empty)
}

pub fn save_draft(store: &mut impl Store, draft: &Snapshot) {
    store.put(
        "draft",
        &serde_json::to_vec(draft).expect("a draft always encodes"),
    );
}

/// Checks the saved draft, then stores its canonical text as the next dispatch.
pub fn dispatch(store: &mut impl Store) -> Result<Dispatch, Problem> {
    let text = snapshot::write(&snapshot::check(&draft(store))?)?;
    let number = count(store) + 1;
    store.put(&format!("dispatch/{number}"), text.as_bytes());
    store.put("dispatch/count", number.to_string().as_bytes());
    Ok(Dispatch {
        number,
        text,
        result: None,
    })
}

/// Every dispatch, newest first.
pub fn dispatches(store: &impl Store) -> Vec<Dispatch> {
    (1..=count(store))
        .rev()
        .filter_map(|number| load(store, number))
        .collect()
}

/// Alice selects the merged run of a dispatched snapshot and records it as the snapshot's result.
/// The same run again changes nothing; a refusal stores nothing.
pub fn record_result(store: &mut impl Store, number: u32, run: &str) -> Result<Dispatch, Problem> {
    let refuse = |code: &str, message: String| Problem {
        code: code.into(),
        message,
    };
    let dispatch = load(store, number)
        .ok_or_else(|| refuse("no-dispatch", format!("there is no dispatched snapshot {number}")))?;
    let found = foreman::run(store, run)
        .ok_or_else(|| refuse("no-run", format!("there is no run {run}")))?;
    let (State::Merged, Some(receipt)) = (found.state, found.merge.clone()) else {
        return Err(refuse(
            "not-merged",
            format!("{run} is not merged: record its merge receipt in Foreman first"),
        ));
    };
    if snapshot::parse(&dispatch.text).ok() != Some(found.snapshot) {
        return Err(refuse(
            "mismatch",
            format!("{run} was not imported from snapshot {number}"),
        ));
    }
    match dispatch.result {
        Some(ref r) if r.run == run => return Ok(dispatch),
        Some(ref r) => {
            return Err(refuse(
                "recorded",
                format!("snapshot {number} already has its result, {}", r.run),
            ));
        }
        None => {}
    }
    let result = SliceResult {
        run: run.into(),
        receipt,
    };
    store.put(
        &format!("dispatch/{number}/result"),
        &serde_json::to_vec(&result).expect("a result always encodes"),
    );
    Ok(Dispatch {
        result: Some(result),
        ..dispatch
    })
}

fn load(store: &impl Store, number: u32) -> Option<Dispatch> {
    let bytes = store.get(&format!("dispatch/{number}"))?;
    Some(Dispatch {
        number,
        text: String::from_utf8(bytes).ok()?,
        result: store
            .get(&format!("dispatch/{number}/result"))
            .and_then(|b| serde_json::from_slice(&b).ok()),
    })
}

fn count(store: &impl Store) -> u32 {
    crate::store::number(store, "dispatch/count")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Memory;

    fn sketch() -> Snapshot {
        Snapshot {
            project: "https://github.com/a/b".into(),
            slice: "S1".into(),
            plan_revision: "A".repeat(40),
            base: "b".repeat(40),
            branch: "slice/S1".into(),
            scope: "Only this.".into(),
            acceptance: vec!["It works.".into()],
            ..Snapshot::empty()
        }
    }

    #[test]
    fn ac1_a_saved_draft_comes_back_and_an_unsaved_one_is_empty() {
        let mut store = Memory::default();
        assert_eq!(draft(&store).version, 1);
        assert_eq!(draft(&store).acceptance, Vec::<String>::new());
        let mut half = Snapshot::empty();
        half.slice = "only a slice".into();
        save_draft(&mut store, &half);
        assert_eq!(draft(&store), half);
    }

    #[test]
    fn ac2_a_bad_draft_stores_nothing() {
        let mut store = Memory::default();
        save_draft(
            &mut store,
            &Snapshot {
                branch: "a b".into(),
                ..sketch()
            },
        );
        assert_eq!(dispatch(&mut store).unwrap_err().code, "invalid-field");
        assert!(dispatches(&store).is_empty());
    }

    #[test]
    fn ac2_ac3_dispatches_are_numbered_kept_and_immutable() {
        let mut store = Memory::default();
        save_draft(&mut store, &sketch());
        let first = dispatch(&mut store).unwrap();
        assert_eq!(first.number, 1);
        assert!(
            first
                .text
                .contains(&format!("\"plan_revision\": \"{}\"", "a".repeat(40)))
        );
        save_draft(
            &mut store,
            &Snapshot {
                scope: "Changed.".into(),
                ..sketch()
            },
        );
        let second = dispatch(&mut store).unwrap();
        assert_eq!(second.number, 2);
        let all = dispatches(&store);
        assert_eq!(all.iter().map(|d| d.number).collect::<Vec<_>>(), vec![2, 1]);
        assert_eq!(all[1], first);
        assert!(all[1].text.contains("Only this."));
    }

    #[test]
    fn s174_3_ac1_ac2_a_merged_run_is_recorded_as_the_result() {
        use crate::evidence::{self, Receipt, Review, Verdict};
        let mut store = Memory::default();
        save_draft(&mut store, &sketch());
        let d = dispatch(&mut store).unwrap();
        assert_eq!(dispatches(&store)[0].result, None);
        assert_eq!(record_result(&mut store, 2, "run-1").unwrap_err().code, "no-dispatch");
        assert_eq!(record_result(&mut store, 0, "run-1").unwrap_err().code, "no-dispatch");
        assert_eq!(record_result(&mut store, 1, "run-1").unwrap_err().code, "no-run");
        let id = foreman::import(&mut store, &format!("  {}\n", d.text)).unwrap().id;
        assert_eq!(record_result(&mut store, 1, &id).unwrap_err().code, "not-merged");
        foreman::confirm_checkout(&mut store, &id, 0, "/c").unwrap();
        foreman::usable_attempt(&mut store, &id, 1);
        foreman::advance_to_checking(&mut store, &id, 3).unwrap();
        let o = evidence::Observation {
            repository: "https://github.com/a/b".into(),
            number: 5,
            target: "main".into(),
            source_repository: "https://github.com/a/b".into(),
            source: "slice/S1".into(),
            head: "c".repeat(40),
            observed_at: "t".into(),
        };
        let input = evidence::Input {
            observation: o,
            diff: "d".into(),
            checks: vec![],
            no_required_checks: true,
        };
        foreman::record_evidence(&mut store, &mut crate::session::Fake::default(), &id, 4, &input).unwrap();
        foreman::usable_review(&mut store, &id, 5);
        let approve = Review { verdict: Verdict::Approve, findings: vec![] };
        foreman::confirm_review(&mut store, &foreman::replied(), &id, 7, 2, &approve).unwrap();
        let receipt = Receipt {
            repository: "https://github.com/a/b".into(),
            number: 5,
            approved_head: "c".repeat(40),
            merge_commit: "e".repeat(40),
            observed_at: "t2".into(),
        };
        foreman::record_merge(&mut store, &id, 8, &receipt).unwrap();
        // Another dispatch of another sketch does not match the run.
        save_draft(&mut store, &Snapshot { scope: "Other.".into(), ..sketch() });
        dispatch(&mut store).unwrap();
        assert_eq!(record_result(&mut store, 2, &id).unwrap_err().code, "mismatch");
        let done = record_result(&mut store, 1, &id).unwrap();
        let result = done.result.clone().unwrap();
        assert_eq!((result.run.as_str(), result.receipt), (id.as_str(), receipt));
        assert_eq!(record_result(&mut store, 1, &id).unwrap(), done);
        assert_eq!(dispatches(&store)[1], done);
        assert_eq!(dispatches(&store)[0].result, None);
    }
}
