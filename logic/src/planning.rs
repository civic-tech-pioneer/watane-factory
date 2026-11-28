//! The Planning page's logic: the draft and the exported snapshots (TECHNICAL 1.1, 1.2).
//! State keys: `draft`, `dispatch/count`, `dispatch/<number>`.

use crate::snapshot::{self, Problem, Snapshot};
use crate::store::Store;

/// One exported snapshot.
#[derive(Debug, PartialEq, Eq)]
pub struct Dispatch {
    pub number: u32,
    pub text: String,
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
    Ok(Dispatch { number, text })
}

/// Every dispatch, newest first.
pub fn dispatches(store: &impl Store) -> Vec<Dispatch> {
    (1..=count(store))
        .rev()
        .filter_map(|number| {
            let bytes = store.get(&format!("dispatch/{number}"))?;
            Some(Dispatch {
                number,
                text: String::from_utf8(bytes).ok()?,
            })
        })
        .collect()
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
}
