//! Alice's evidence: her PR observation, its diff and the project-required checks at checking,
//! her transcription of a review and her merge receipt (TECHNICAL 1.2). It is input data
//! (TECHNICAL 3, 4): every field is bounded and checked before anything is stored, and it cannot
//! name a repository or source branch other than the snapshot's, nor a receipt for another PR or
//! head than the approved one.

use crate::snapshot::{self, Problem, Snapshot};
use serde::{Deserialize, Serialize};

/// The longest diff, in bytes: the harness's limit of one call (256 KiB).
pub const DIFF_LIMIT: usize = 262_144;
/// The most required checks of one revision.
pub const CHECKS_LIMIT: usize = 100;
/// The longest check name, in bytes.
pub const NAME_LIMIT: usize = 200;
/// The longest check reference or summary, in bytes.
pub const TEXT_LIMIT: usize = 1_000;
/// The longest observation time, in bytes.
pub const TIME_LIMIT: usize = 64;

/// Alice's report of the open PR. The repository is kept in the snapshot's spelling, the head
/// in lowercase.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Observation {
    pub repository: String,
    pub number: i64,
    pub target: String,
    pub source_repository: String,
    pub source: String,
    pub head: String,
    pub observed_at: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Pass,
    Fail,
}

/// A project-required check; no outcome is pending.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    pub name: String,
    pub outcome: Option<Outcome>,
    pub reference: String,
    pub summary: String,
}

/// What Alice records at checking.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    pub observation: Observation,
    pub diff: String,
    pub checks: Vec<Check>,
    pub no_required_checks: bool,
}

/// One evidence revision of a run, as stored under `run/<n>/evidence/<revision>`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidence {
    pub revision: u32,
    pub observation: Observation,
    pub diff: String,
    pub checks: Vec<Check>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Passing,
    Failing,
    Pending,
}

impl Evidence {
    /// Failing when a check failed, else pending when one has no outcome, else passing (the
    /// confirmed empty set too).
    pub fn status(&self) -> Status {
        let has = |o: Option<Outcome>| self.checks.iter().any(|c| c.outcome == o);
        if has(Some(Outcome::Fail)) {
            Status::Failing
        } else if has(None) {
            Status::Pending
        } else {
            Status::Passing
        }
    }

    /// Why the run waits at this revision: its failed checks, else its pending ones.
    pub fn reason(&self) -> Option<String> {
        let named = |o: Option<Outcome>| {
            self.checks
                .iter()
                .filter(move |c| c.outcome == o)
                .map(|c| format!("`{}`", c.name))
        };
        match self.status() {
            Status::Passing => None,
            Status::Failing => Some(
                self.checks
                    .iter()
                    .filter(|c| c.outcome == Some(Outcome::Fail))
                    .map(|c| format!("Check `{}` failed: {}", c.name, c.summary))
                    .collect::<Vec<_>>()
                    .join(". ")
                    + ".",
            ),
            Status::Pending => Some(format!(
                "Pending checks: {}.",
                named(None).collect::<Vec<_>>().join(", ")
            )),
        }
    }

    /// The same bundle as `other`: the observation without its time, the diff and the checks.
    pub fn same(&self, other: &Evidence) -> bool {
        let bare = |o: &Observation| Observation {
            observed_at: String::new(),
            ..o.clone()
        };
        bare(&self.observation) == bare(&other.observation)
            && self.diff == other.diff
            && self.checks == other.checks
    }
}

/// Checks Alice's input against the run's snapshot and, once a revision exists, against the
/// first observation (repository, number and target are fixed for the run). The first problem is
/// the answer. Gives the revision's content with `revision` 0, for the caller to number.
pub fn check(
    input: &Input,
    snapshot: &Snapshot,
    first: Option<&Observation>,
) -> Result<Evidence, Problem> {
    let o = &input.observation;
    let project = &snapshot.project;
    snapshot::project(&o.repository, "repository")?;
    if !o.repository.eq_ignore_ascii_case(project) {
        return Err(Problem::invalid(
            "repository",
            &format!("must be the snapshot's project, {project}"),
        ));
    }
    if o.number <= 0 {
        return Err(Problem::invalid("number", "must be a positive PR number"));
    }
    snapshot::branch(&o.target, "target")?;
    snapshot::project(&o.source_repository, "source-repository")?;
    if !o.source_repository.eq_ignore_ascii_case(project) {
        return Err(Problem::invalid(
            "source-repository",
            &format!(
                "must be {project}: the source branch must originate in the project's own repository"
            ),
        ));
    }
    if o.source != snapshot.branch {
        return Err(Problem::invalid(
            "source",
            &format!("must be the snapshot's branch, {}", snapshot.branch),
        ));
    }
    if o.target == o.source {
        return Err(Problem::invalid(
            "target",
            "must differ from the source branch",
        ));
    }
    let head = snapshot::object_id(&o.head, "head")?;
    if head.len() != snapshot.base.len() {
        return Err(Problem::invalid(
            "head",
            &format!(
                "must use the run's object format ({} hexadecimal digits, as `base`)",
                snapshot.base.len()
            ),
        ));
    }
    if o.observed_at.trim().is_empty() {
        return Err(Problem::invalid("observed-at", "must not be empty"));
    }
    if o.observed_at.len() > TIME_LIMIT {
        return Err(Problem::invalid("observed-at", "is longer than 64 bytes"));
    }
    if input.diff.trim().is_empty() {
        return Err(Problem::invalid("diff", "must not be empty"));
    }
    if input.diff.len() > DIFF_LIMIT {
        return Err(Problem::invalid(
            "diff",
            &format!(
                "is {} bytes; the limit is {DIFF_LIMIT} bytes (256 KiB)",
                input.diff.len()
            ),
        ));
    }
    checks(&input.checks, input.no_required_checks)?;
    if let Some(first) = first {
        if o.number != first.number {
            return Err(fixed("number", &format!("#{}", first.number)));
        }
        if o.target != first.target {
            return Err(fixed("target", &first.target));
        }
    }
    Ok(Evidence {
        revision: 0,
        observation: Observation {
            repository: project.clone(),
            source_repository: project.clone(),
            head,
            ..o.clone()
        },
        diff: input.diff.clone(),
        checks: input.checks.clone(),
    })
}

fn fixed(field: &str, value: &str) -> Problem {
    Problem {
        code: "fixed".into(),
        message: format!("`{field}` is fixed for this run at {value}"),
    }
}

fn checks(checks: &[Check], none_required: bool) -> Result<(), Problem> {
    if checks.is_empty() && !none_required {
        return Err(Problem::invalid(
            "checks",
            "is empty: confirm `no-required-checks` when the project requires none",
        ));
    }
    if !checks.is_empty() && none_required {
        return Err(Problem::invalid(
            "no-required-checks",
            "must be false when checks are given",
        ));
    }
    if checks.len() > CHECKS_LIMIT {
        return Err(Problem::invalid(
            "checks",
            &format!("holds {} checks; the limit is {CHECKS_LIMIT}", checks.len()),
        ));
    }
    for (i, c) in checks.iter().enumerate() {
        let at = |f: &str| format!("checks[{}].{f}", i + 1);
        if c.name.trim().is_empty() {
            return Err(Problem::invalid(&at("name"), "must not be empty"));
        }
        if c.name.len() > NAME_LIMIT {
            return Err(Problem::invalid(&at("name"), "is longer than 200 bytes"));
        }
        if let Some(j) = checks[..i].iter().position(|d| d.name == c.name) {
            return Err(Problem::invalid(
                &at("name"),
                &format!("repeats `checks[{}].name`", j + 1),
            ));
        }
        for (field, text) in [("reference", &c.reference), ("summary", &c.summary)] {
            if text.len() > TEXT_LIMIT {
                return Err(Problem::invalid(&at(field), "is longer than 1000 bytes"));
            }
            if c.outcome.is_some() && text.trim().is_empty() {
                return Err(Problem::invalid(
                    &at(field),
                    "must not be empty when the check has a result",
                ));
            }
        }
    }
    Ok(())
}

/// The most findings of one review.
pub const FINDINGS_LIMIT: usize = 100;
/// The longest finding location, in bytes.
pub const LOCATION_LIMIT: usize = 1_000;
/// The longest finding reason, in bytes.
pub const REASON_LIMIT: usize = 4_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Verdict {
    Approve,
    RequestChanges,
}

/// One finding: its location, or `None` for the whole slice, and its reason.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub location: Option<String>,
    pub reason: String,
}

/// A review's verdict and findings, as Alice transcribed and confirmed them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Review {
    pub verdict: Verdict,
    pub findings: Vec<Finding>,
}

/// Checks Alice's transcription of a review before anything is stored. The first problem is the
/// answer. A request for changes names at least one finding.
pub fn check_review(review: &Review) -> Result<(), Problem> {
    let findings = &review.findings;
    if findings.len() > FINDINGS_LIMIT {
        return Err(Problem::invalid(
            "findings",
            &format!(
                "holds {} findings; the limit is {FINDINGS_LIMIT}",
                findings.len()
            ),
        ));
    }
    if review.verdict == Verdict::RequestChanges && findings.is_empty() {
        return Err(Problem::invalid(
            "findings",
            "is empty: a request for changes names at least one finding",
        ));
    }
    for (i, f) in findings.iter().enumerate() {
        let at = |field: &str| format!("findings[{}].{field}", i + 1);
        if let Some(location) = &f.location {
            if location.trim().is_empty() {
                return Err(Problem::invalid(
                    &at("location"),
                    "must not be empty: leave it out for the whole slice",
                ));
            }
            if location.len() > LOCATION_LIMIT {
                return Err(Problem::invalid(&at("location"), "is longer than 1000 bytes"));
            }
        }
        if f.reason.trim().is_empty() {
            return Err(Problem::invalid(&at("reason"), "must not be empty"));
        }
        if f.reason.len() > REASON_LIMIT {
            return Err(Problem::invalid(&at("reason"), "is longer than 4000 bytes"));
        }
    }
    Ok(())
}

/// The most excerpts Alice adds to one review attempt.
pub const EXCERPTS_LIMIT: usize = 16;

/// Checks an excerpt Alice adds to a review before anything is stored, the first problem being the
/// answer: it refers to the reviewed head (compared in lowercase), its text is nonempty, and the
/// attempt holds fewer than 16. Gives the head as the revision holds it.
pub fn check_excerpt(head: &str, text: &str, reviewed: &str, held: usize) -> Result<String, Problem> {
    if head.to_ascii_lowercase() != reviewed {
        return Err(Problem::invalid(
            "head",
            &format!("must be the reviewed head {reviewed}: an excerpt refers to the same head"),
        ));
    }
    if text.trim().is_empty() {
        return Err(Problem::invalid("text", "must not be empty"));
    }
    if held >= EXCERPTS_LIMIT {
        return Err(Problem::invalid(
            "excerpts",
            &format!("already holds {held} excerpts; the limit is {EXCERPTS_LIMIT}"),
        ));
    }
    Ok(reviewed.into())
}

/// Alice's receipt of her merge. The repository is kept in the snapshot's spelling, the object
/// IDs in lowercase; the approved head and the merge commit are separate fields, even when equal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    pub repository: String,
    pub number: i64,
    pub approved_head: String,
    pub merge_commit: String,
    pub observed_at: String,
}

/// Checks a receipt against the run's snapshot and the approved evidence revision: the same
/// repository, PR and head. The first problem is the answer. Gives the receipt normalized.
pub fn check_receipt(
    receipt: &Receipt,
    snapshot: &Snapshot,
    approved: &Evidence,
) -> Result<Receipt, Problem> {
    let project = &snapshot.project;
    snapshot::project(&receipt.repository, "repository")?;
    if !receipt.repository.eq_ignore_ascii_case(project) {
        return Err(Problem::invalid(
            "repository",
            &format!("must be the snapshot's project, {project}"),
        ));
    }
    let o = &approved.observation;
    if receipt.number != o.number {
        return Err(Problem::invalid(
            "number",
            &format!("must be the approved PR, #{}", o.number),
        ));
    }
    let head = snapshot::object_id(&receipt.approved_head, "approved-head")?;
    if head != o.head {
        return Err(Problem::invalid(
            "approved-head",
            &format!(
                "must be the head approved at evidence revision {}, {}: record a new observation \
                 for another head",
                approved.revision, o.head
            ),
        ));
    }
    let merge = snapshot::object_id(&receipt.merge_commit, "merge-commit")?;
    if merge.len() != snapshot.base.len() {
        return Err(Problem::invalid(
            "merge-commit",
            &format!(
                "must use the run's object format ({} hexadecimal digits, as `base`)",
                snapshot.base.len()
            ),
        ));
    }
    if receipt.observed_at.trim().is_empty() {
        return Err(Problem::invalid("observed-at", "must not be empty"));
    }
    if receipt.observed_at.len() > TIME_LIMIT {
        return Err(Problem::invalid("observed-at", "is longer than 64 bytes"));
    }
    Ok(Receipt {
        repository: project.clone(),
        number: o.number,
        approved_head: head,
        merge_commit: merge,
        observed_at: receipt.observed_at.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: &str = "https://github.com/Owner/Repo";

    fn snap() -> Snapshot {
        Snapshot {
            version: 1,
            project: P.into(),
            slice: "S1".into(),
            plan_revision: "a".repeat(40),
            base: "b".repeat(40),
            branch: "slice/S1".into(),
            scope: "x".into(),
            acceptance: vec!["y".into()],
            decisions: vec![],
        }
    }

    fn input() -> Input {
        Input {
            observation: Observation {
                repository: "https://github.com/owner/REPO".into(),
                number: 7,
                target: "main".into(),
                source_repository: P.into(),
                source: "slice/S1".into(),
                head: "C".repeat(40),
                observed_at: "2026-11-28T22:00:00Z".into(),
            },
            diff: "diff --git a/x b/x\n".into(),
            checks: vec![Check {
                name: "gate".into(),
                outcome: Some(Outcome::Pass),
                reference: "check-mod.sh".into(),
                summary: "ok".into(),
            }],
            no_required_checks: false,
        }
    }

    fn refused(f: impl FnOnce(&mut Input)) -> Problem {
        let mut i = input();
        f(&mut i);
        check(&i, &snap(), None).unwrap_err()
    }

    #[test]
    fn s173_2_ac1_each_field_is_checked_in_order() {
        let cases: Vec<(Box<dyn FnOnce(&mut Input)>, &str)> = vec![
            (Box::new(|i| i.observation.repository = "https://github.com/a/b".into()),
             "`repository` must be the snapshot's project, https://github.com/Owner/Repo"),
            (Box::new(|i| i.observation.repository = "HTTPS://github.com/Owner/Repo".into()),
             "`repository` must start with https://github.com/ in lowercase"),
            (Box::new(|i| i.observation.repository = "github.com/Owner/Repo".into()),
             "`repository` must be https://github.com/<owner>/<repo>, without credentials, query, fragment, trailing slash or .git"),
            (Box::new(|i| i.observation.number = 0), "`number` must be a positive PR number"),
            (Box::new(|i| i.observation.number = -3), "`number` must be a positive PR number"),
            (Box::new(|i| i.observation.target = "a..b".into()), "`target` must not hold .., @{ or //"),
            (Box::new(|i| i.observation.source_repository = "https://github.com/fork/Repo".into()),
             "`source-repository` must be https://github.com/Owner/Repo: the source branch must originate in the project's own repository"),
            (Box::new(|i| i.observation.source = "other".into()), "`source` must be the snapshot's branch, slice/S1"),
            (Box::new(|i| i.observation.target = "slice/S1".into()), "`target` must differ from the source branch"),
            (Box::new(|i| i.observation.head = "c0ffee".into()),
             "`head` must be a full commit object ID (40 or 64 hexadecimal digits)"),
            (Box::new(|i| i.observation.head = "c".repeat(64)),
             "`head` must use the run's object format (40 hexadecimal digits, as `base`)"),
            (Box::new(|i| i.observation.observed_at = " ".into()), "`observed-at` must not be empty"),
            (Box::new(|i| i.observation.observed_at = "t".repeat(65)), "`observed-at` is longer than 64 bytes"),
            (Box::new(|i| i.diff = "\n".into()), "`diff` must not be empty"),
            (Box::new(|i| i.diff = "d".repeat(DIFF_LIMIT + 1)),
             "`diff` is 262145 bytes; the limit is 262144 bytes (256 KiB)"),
            (Box::new(|i| i.checks.clear()),
             "`checks` is empty: confirm `no-required-checks` when the project requires none"),
            (Box::new(|i| i.no_required_checks = true), "`no-required-checks` must be false when checks are given"),
            (Box::new(|i| i.checks = vec![i.checks[0].clone(); CHECKS_LIMIT + 1]),
             "`checks` holds 101 checks; the limit is 100"),
            (Box::new(|i| i.checks[0].name = "".into()), "`checks[1].name` must not be empty"),
            (Box::new(|i| i.checks[0].name = "n".repeat(201)), "`checks[1].name` is longer than 200 bytes"),
            (Box::new(|i| i.checks.push(i.checks[0].clone())), "`checks[2].name` repeats `checks[1].name`"),
            (Box::new(|i| i.checks[0].summary = "s".repeat(1001)), "`checks[1].summary` is longer than 1000 bytes"),
            (Box::new(|i| i.checks[0].reference = "".into()),
             "`checks[1].reference` must not be empty when the check has a result"),
        ];
        for (f, message) in cases {
            let p = refused(f);
            assert_eq!((p.code.as_str(), p.message.as_str()), ("invalid-field", message));
        }
        // Two problems: the first in order is named.
        let p = refused(|i| {
            i.diff.clear();
            i.observation.number = 0;
        });
        assert_eq!(p.message, "`number` must be a positive PR number");
    }

    #[test]
    fn s173_2_ac1_pending_needs_no_reference_and_the_empty_set_needs_the_flag() {
        let mut i = input();
        i.checks[0] = Check {
            name: "ci".into(),
            outcome: None,
            reference: "".into(),
            summary: "".into(),
        };
        assert_eq!(check(&i, &snap(), None).unwrap().status(), Status::Pending);
        i.checks.clear();
        i.no_required_checks = true;
        assert_eq!(check(&i, &snap(), None).unwrap().status(), Status::Passing);
    }

    #[test]
    fn s173_2_ac1_number_and_target_are_fixed_once_recorded() {
        let first = check(&input(), &snap(), None).unwrap().observation;
        let mut i = input();
        i.observation.number = 8;
        let p = check(&i, &snap(), Some(&first)).unwrap_err();
        assert_eq!((p.code.as_str(), p.message.as_str()), ("fixed", "`number` is fixed for this run at #7"));
        let mut i = input();
        i.observation.target = "release".into();
        let p = check(&i, &snap(), Some(&first)).unwrap_err();
        assert_eq!(p.message, "`target` is fixed for this run at main");
        assert!(check(&input(), &snap(), Some(&first)).is_ok());
    }

    #[test]
    fn s173_2_ac2_normalized_status_and_reason() {
        let e = check(&input(), &snap(), None).unwrap();
        assert_eq!(e.observation.repository, P);
        assert_eq!(e.observation.head, "c".repeat(40));
        assert_eq!((e.status(), e.reason()), (Status::Passing, None));
        let mut i = input();
        i.checks.push(Check {
            name: "lint".into(),
            outcome: Some(Outcome::Fail),
            reference: "ci/42".into(),
            summary: "2 warnings".into(),
        });
        i.checks.push(Check {
            name: "user-sim".into(),
            outcome: None,
            reference: "".into(),
            summary: "".into(),
        });
        let e = check(&i, &snap(), None).unwrap();
        assert_eq!(e.status(), Status::Failing);
        assert_eq!(e.reason().as_deref(), Some("Check `lint` failed: 2 warnings."));
        i.checks.remove(1);
        let e = check(&i, &snap(), None).unwrap();
        assert_eq!(e.reason().as_deref(), Some("Pending checks: `user-sim`."));
    }

    #[test]
    fn s173_2_ac3_the_same_bundle_ignores_the_time() {
        let a = check(&input(), &snap(), None).unwrap();
        let mut i = input();
        i.observation.observed_at = "later".into();
        assert!(a.same(&check(&i, &snap(), None).unwrap()));
        i.observation.head = "d".repeat(40);
        assert!(!a.same(&check(&i, &snap(), None).unwrap()));
        let mut i = input();
        i.diff.push('x');
        assert!(!a.same(&check(&i, &snap(), None).unwrap()));
        let mut i = input();
        i.checks[0].summary = "fine".into();
        assert!(!a.same(&check(&i, &snap(), None).unwrap()));
    }

    fn finding(location: Option<&str>, reason: &str) -> Finding {
        Finding {
            location: location.map(Into::into),
            reason: reason.into(),
        }
    }

    #[test]
    fn s174_1_ac3_a_review_is_checked_in_order() {
        let ok = |verdict, findings| check_review(&Review { verdict, findings });
        assert!(ok(Verdict::Approve, vec![]).is_ok());
        assert!(ok(Verdict::RequestChanges, vec![finding(None, "whole slice")]).is_ok());
        let cases = [
            (Verdict::RequestChanges, vec![], "`findings` is empty: a request for changes names at least one finding"),
            (Verdict::Approve, vec![finding(None, "x"); FINDINGS_LIMIT + 1], "`findings` holds 101 findings; the limit is 100"),
            (Verdict::Approve, vec![finding(None, "x"), finding(Some(" "), "y")],
             "`findings[2].location` must not be empty: leave it out for the whole slice"),
            (Verdict::Approve, vec![finding(Some(&"l".repeat(1001)), "y")], "`findings[1].location` is longer than 1000 bytes"),
            (Verdict::Approve, vec![finding(Some("a.rs:1"), "\n")], "`findings[1].reason` must not be empty"),
            (Verdict::Approve, vec![finding(None, &"r".repeat(4001))], "`findings[1].reason` is longer than 4000 bytes"),
        ];
        for (verdict, findings, message) in cases {
            let p = ok(verdict, findings).unwrap_err();
            assert_eq!((p.code.as_str(), p.message.as_str()), ("invalid-field", message));
        }
    }

    fn receipt() -> Receipt {
        Receipt {
            repository: "https://github.com/owner/repo".into(),
            number: 7,
            approved_head: "C".repeat(40),
            merge_commit: "C".repeat(40),
            observed_at: "2026-11-29T00:00:00Z".into(),
        }
    }

    #[test]
    fn s174_2_ac1_ac3_a_receipt_matches_the_approved_revision() {
        let approved = check(&input(), &snap(), None).unwrap();
        let r = check_receipt(&receipt(), &snap(), &approved).unwrap();
        assert_eq!(r.repository, P);
        assert_eq!((r.approved_head.as_str(), r.merge_commit.as_str()), (&*"c".repeat(40), &*"c".repeat(40)));
        let cases: Vec<(Box<dyn FnOnce(&mut Receipt)>, &str)> = vec![
            (Box::new(|r| r.repository = "https://github.com/a/b".into()),
             "`repository` must be the snapshot's project, https://github.com/Owner/Repo"),
            (Box::new(|r| r.number = 8), "`number` must be the approved PR, #7"),
            (Box::new(|r| r.approved_head = "c0ffee".into()),
             "`approved-head` must be a full commit object ID (40 or 64 hexadecimal digits)"),
            (Box::new(|r| r.approved_head = "d".repeat(40)),
             "`approved-head` must be the head approved at evidence revision 0, cccccccccccccccccccccccccccccccccccccccc: record a new observation for another head"),
            (Box::new(|r| r.merge_commit = "e".repeat(64)),
             "`merge-commit` must use the run's object format (40 hexadecimal digits, as `base`)"),
            (Box::new(|r| r.observed_at = "".into()), "`observed-at` must not be empty"),
            (Box::new(|r| r.observed_at = "t".repeat(65)), "`observed-at` is longer than 64 bytes"),
        ];
        for (f, message) in cases {
            let mut r = receipt();
            f(&mut r);
            let p = check_receipt(&r, &snap(), &approved).unwrap_err();
            assert_eq!((p.code.as_str(), p.message.as_str()), ("invalid-field", message));
        }
    }
}
