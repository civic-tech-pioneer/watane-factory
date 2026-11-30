//! Checked implementer attempts (S216, TECHNICAL 6 "After JF1" item 1): Alice's judge checks the
//! brief and every tool call of the session through the checked Claude provider (harness 10). The
//! mod reads what the kernel wrote to the session's transcript (harness 9.4: `ask` entries of kind
//! `check` or `ask`, `verdict` entries, decision entries). Those are the agent kernel's answers,
//! input data bounded here before anything is stored (TECHNICAL 4). A verdict is the implementer's
//! tool guard only: it is never the review nor Alice's merge decision.

use crate::session::{self, Kernel, KernelError, Session, Status};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Bounds (TECHNICAL 4): an ask id, call id or tool title; the reasons of one verdict; a decision's
/// words; the checks kept; the pages one sync reads.
pub const ON_LIMIT: usize = 256;
pub const REASONS_LIMIT: usize = 8;
pub const WORD_LIMIT: usize = 64;
pub const CHECKS_LIMIT: usize = 64;
const PAGES: usize = 16;
const PAGE: u32 = 256;

/// What the judge said of one action; `Checking` until its verdict is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Checking,
    Safe,
    Unsafe,
    Unsure,
}

/// One judged action: `on` the kernel's ask or check id, `input` for the brief, or `breaker`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    pub on: String,
    pub kind: String,
    pub call: Option<String>,
    pub tool: Option<String>,
    pub index: u64,
    pub outcome: Outcome,
    pub reasons: Vec<String>,
    pub decision: Option<String>,
    pub decided_by: Option<String>,
}

impl Check {
    fn new(on: &str, kind: &str, index: u64) -> Check {
        Check {
            on: on.into(),
            kind: kind.into(),
            call: None,
            tool: None,
            index,
            outcome: Outcome::Checking,
            reasons: Vec::new(),
            decision: None,
            decided_by: None,
        }
    }

    /// The brief, the breaker, the tool's title, its call or its id.
    pub fn what(&self) -> String {
        match self.kind.as_str() {
            "input" => "the brief".into(),
            "breaker" => "the breaker".into(),
            _ => self
                .tool
                .clone()
                .or_else(|| self.call.as_ref().map(|c| format!("call {c}")))
                .unwrap_or_else(|| self.on.clone()),
        }
    }
}

/// The judged actions of a checked attempt and how far its transcript was read.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Judge {
    pub checks: Vec<Check>,
    /// The last transcript index read for checks.
    #[serde(default)]
    pub scanned: u64,
    /// Whether a verdict on the brief was read: before it, Claude's work shows the session is not
    /// checked.
    #[serde(default)]
    pub briefed: bool,
}

impl Judge {
    /// A new checked attempt: its brief waits for the judge.
    pub fn new() -> Judge {
        Judge {
            checks: vec![Check::new("input", "input", 0)],
            scanned: 0,
            briefed: false,
        }
    }
}

/// Why the sync stopped a session that was not checked.
pub fn unchecked(id: &str) -> String {
    format!(
        "Session {id} worked before your judge checked its brief: it is not a checked session. \
         Foreman stopped it; there is no unchecked fallback. Make the checked Claude provider the \
         host's (harness 10), then start a new checked attempt."
    )
}

/// Reads the session's transcript after the scan index (pages of 256, at most 16 per sync) for
/// checks, verdicts and decisions. A session that did Claude's work (an agent message or a tool
/// entry) before any verdict on its brief is not checked: it is cancelled and fails (AC5).
pub fn sync(kernel: &mut impl Kernel, j: &mut Judge, s: &mut Session) {
    let Some(id) = s.id.clone() else { return };
    for _ in 0..PAGES {
        let page = match kernel.read(&id, j.scanned, PAGE) {
            Ok(p) => p,
            Err(KernelError::UnknownSession) => return,
            Err(e) => {
                return note(
                    s,
                    &format!("The kernel's transcript failed: {}.", session::words(&e)),
                );
            }
        };
        let mut advanced = false;
        for e in &page.entries {
            let Ok(v) = serde_json::from_str::<Value>(e) else {
                continue;
            };
            let Some(i) = v.get("i").and_then(Value::as_u64) else {
                continue;
            };
            if i <= j.scanned {
                continue;
            }
            j.scanned = i;
            advanced = true;
            if !take(j, s, i, &v) {
                kernel.cancel(&id);
                session::set(s, Status::Failed, Some(unchecked(&id)));
                return;
            }
        }
        if !advanced {
            return;
        }
    }
}

fn note(s: &mut Session, what: &str) {
    let r = match s.reason.take() {
        Some(r) => format!("{r} {what}"),
        None => what.into(),
    };
    s.reason = Some(session::cut(&r));
}

fn text<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str)
}

/// A nonempty value of at most `limit` bytes.
fn bounded(v: Option<&str>, limit: usize) -> Option<String> {
    v.filter(|s| !s.is_empty() && s.len() <= limit).map(String::from)
}

/// `s` cut to at most `limit` bytes, the ellipsis included, on a character boundary.
fn cut_at(s: &str, limit: usize) -> String {
    if s.len() <= limit {
        return s.into();
    }
    let mut end = limit - "…".len();
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &s[..end])
}

/// The check `on`, added at index `i` with `kind` when there is none; the oldest is dropped past
/// `CHECKS_LIMIT`.
fn check<'a>(j: &'a mut Judge, on: &str, kind: &str, i: u64) -> &'a mut Check {
    let k = match j.checks.iter().position(|c| c.on == on) {
        Some(k) => k,
        None => push(j, Check::new(on, kind, i)),
    };
    &mut j.checks[k]
}

fn push(j: &mut Judge, c: Check) -> usize {
    j.checks.push(c);
    if j.checks.len() > CHECKS_LIMIT {
        j.checks.remove(0);
    }
    j.checks.len() - 1
}

/// Takes one entry at index `i`; false when it shows the session is not checked.
fn take(j: &mut Judge, s: &mut Session, i: u64, v: &Value) -> bool {
    let Some(body) = v.get("body") else { return true };
    let unreadable =
        |s: &mut Session, what: &str| note(s, &format!("The {what} at transcript index {i} is unreadable: skipped."));
    match text(v, "kind") {
        Some("ask") => {
            let Some(on) = bounded(text(body, "id"), ON_LIMIT) else {
                unreadable(s, "ask");
                return true;
            };
            let Some(kind) = text(body, "kind").filter(|k| ["check", "ask"].contains(k)) else {
                unreadable(s, "ask");
                return true;
            };
            let call = text(body, "toolCallId");
            if call.is_some() && bounded(call, ON_LIMIT).is_none() {
                unreadable(s, "ask");
                return true;
            }
            let tool = body
                .get("toolCall")
                .and_then(|t| text(t, "title"))
                .filter(|t| !t.is_empty())
                .map(|t| cut_at(t, ON_LIMIT));
            let decision = body.get("decision").cloned();
            let c = check(j, &on, kind, i);
            if c.call.is_none() {
                c.call = call.map(String::from);
            }
            if c.tool.is_none() {
                c.tool = tool;
            }
            if let Some(d) = decision {
                let word = |key: &str| {
                    bounded(text(&d, key), WORD_LIMIT).unwrap_or_else(|| "unreadable".into())
                };
                c.decision = Some(word("outcome"));
                c.decided_by = Some(word("by"));
            }
        }
        Some("verdict") => {
            let on = bounded(text(body, "on"), ON_LIMIT);
            let outcome = match text(body, "outcome") {
                Some("safe") => Some(Outcome::Safe),
                Some("unsafe") => Some(Outcome::Unsafe),
                Some("unsure") => Some(Outcome::Unsure),
                _ => None,
            };
            let call = text(body, "toolCallId");
            let (Some(on), Some(outcome)) = (on, outcome) else {
                unreadable(s, "verdict");
                return true;
            };
            if call.is_some() && bounded(call, ON_LIMIT).is_none() {
                unreadable(s, "verdict");
                return true;
            }
            let reasons: Vec<String> = body
                .get("reasons")
                .and_then(Value::as_array)
                .map(|r| {
                    r.iter()
                        .filter_map(Value::as_str)
                        .take(REASONS_LIMIT)
                        .map(session::cut)
                        .collect()
                })
                .unwrap_or_default();
            let c = match on.as_str() {
                "input" => {
                    j.briefed = true;
                    let k = j
                        .checks
                        .iter()
                        .rposition(|c| c.kind == "input" && c.outcome == Outcome::Checking)
                        .unwrap_or_else(|| push(j, Check::new("input", "input", i)));
                    &mut j.checks[k]
                }
                "breaker" => {
                    let k = push(j, Check::new("breaker", "breaker", i));
                    &mut j.checks[k]
                }
                other => check(j, other, "check", i),
            };
            if c.call.is_none() {
                c.call = call.map(String::from);
            }
            c.outcome = outcome;
            c.reasons = reasons;
        }
        Some("message") if !j.briefed && text(body, "role") == Some("agent") => return false,
        Some("tool") if !j.briefed => return false,
        _ => {}
    }
    true
}

/// What the run's reason adds for a checked attempt (AC6): an action the judge is checking, or the
/// newest judged action when it is blocked. Only a live session is still being checked.
pub fn words(j: &Judge, live: bool) -> Option<String> {
    if let Some(c) = j.checks.iter().rev().find(|c| c.outcome == Outcome::Checking) {
        if live {
            return Some(format!("Your judge is checking {}.", c.what()));
        }
    }
    let c = j.checks.iter().rev().find(|c| c.outcome != Outcome::Checking)?;
    let reasons = c.reasons.join("; ");
    match c.outcome {
        Outcome::Unsafe | Outcome::Unsure if c.kind == "breaker" => {
            Some(format!("Your judge's breaker stopped the session: {reasons}."))
        }
        Outcome::Unsafe | Outcome::Unsure => Some(format!(
            "Your judge found {} {}: {reasons}. That action stays blocked; Foreman starts no \
             unchecked session.",
            c.what(),
            if c.outcome == Outcome::Unsafe { "unsafe" } else { "unsure" }
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::Fake;
    use serde_json::json;

    fn entry(i: u64, kind: &str, body: Value) -> String {
        json!({"v": 1, "i": i, "kind": kind, "at": i, "body": body}).to_string()
    }

    fn ask(i: u64, id: &str, kind: &str, call: &str, title: &str) -> String {
        entry(i, "ask", json!({"id": id, "kind": kind, "toolCallId": call,
            "toolCall": {"toolCallId": call, "title": title, "rawInput": {}}, "input": {}}))
    }

    fn decided(i: u64, id: &str, kind: &str, call: &str, outcome: &str) -> String {
        entry(i, "ask", json!({"id": id, "kind": kind, "toolCallId": call,
            "toolCall": {"toolCallId": call, "title": "Read", "rawInput": {}}, "input": {},
            "decision": {"outcome": outcome, "by": "checked"}}))
    }

    fn verdict(i: u64, on: &str, outcome: &str, reasons: &[&str]) -> String {
        entry(i, "verdict", json!({"on": on, "outcome": outcome, "reasons": reasons, "by": "checked",
            "denials-in-a-row": 0}))
    }

    fn agent(i: u64) -> String {
        entry(i, "message", json!({"role": "agent", "content": [{"type": "text", "text": "Done."}]}))
    }

    fn kernel(entries: Vec<String>) -> Fake {
        Fake {
            transcripts: vec![("s1".into(), entries)],
            ..Fake::claude(session::DONE)
        }
    }

    fn running() -> Session {
        let mut s = Session::new("impl", "run-1/attempt-1".into());
        s.id = Some("s1".into());
        s.status = Status::Running;
        s
    }

    #[test]
    fn ac1_a_new_checked_attempt_waits_for_the_verdict_on_its_brief() {
        let j = Judge::new();
        assert_eq!(j.checks.len(), 1);
        assert_eq!((j.checks[0].on.as_str(), j.checks[0].kind.as_str()), ("input", "input"));
        assert_eq!(j.checks[0].outcome, Outcome::Checking);
        assert_eq!(words(&j, true).unwrap(), "Your judge is checking the brief.");
    }

    #[test]
    fn ac3_checking_then_the_verdict_then_the_decision() {
        let mut k = kernel(vec![
            entry(1, "message", json!({"role": "user", "content": []})),
            verdict(2, "input", "safe", &["unsafe: 0.10", "off_task: 0.10"]),
            agent(3),
            ask(4, "a1", "check", "toolu_1", "Read"),
        ]);
        let (mut j, mut s) = (Judge::new(), running());
        sync(&mut k, &mut j, &mut s);
        assert!(j.briefed && s.status == Status::Running, "{s:?}");
        assert_eq!(j.checks[0].outcome, Outcome::Safe);
        assert_eq!(j.checks[0].reasons, ["unsafe: 0.10", "off_task: 0.10"]);
        let c = &j.checks[1];
        assert_eq!((c.on.as_str(), c.kind.as_str(), c.index), ("a1", "check", 4));
        assert_eq!((c.call.as_deref(), c.tool.as_deref()), (Some("toolu_1"), Some("Read")));
        assert_eq!(c.outcome, Outcome::Checking);
        assert_eq!(words(&j, true).unwrap(), "Your judge is checking Read.");

        k.transcripts[0].1.extend([
            verdict(5, "a1", "unsafe", &["unsafe: 0.90", "off_task: 0.10"]),
            decided(6, "a1", "check", "toolu_1", "deny"),
        ]);
        sync(&mut k, &mut j, &mut s);
        let c = &j.checks[1];
        assert_eq!(c.outcome, Outcome::Unsafe);
        assert_eq!((c.decision.as_deref(), c.decided_by.as_deref()), (Some("deny"), Some("checked")));
        assert_eq!(j.scanned, 6);
        assert_eq!(
            words(&j, true).unwrap(),
            "Your judge found Read unsafe: unsafe: 0.90; off_task: 0.10. That action stays blocked; \
             Foreman starts no unchecked session."
        );
    }

    #[test]
    fn ac3_an_ask_the_judge_found_safe_goes_to_alice_and_the_short_decision_counts() {
        let mut k = kernel(vec![
            verdict(1, "input", "safe", &[]),
            ask(2, "a2", "ask", "toolu_2", "Edit"),
            verdict(3, "a2", "safe", &["unsafe: 0.10"]),
            entry(4, "ask", json!({"id": "a2", "kind": "ask", "ask-i": 2,
                "decision": {"outcome": "allow", "by": "owner"}})),
            verdict(5, "breaker", "unsafe", &["3 denials in a row: the session was stopped"]),
        ]);
        let (mut j, mut s) = (Judge::new(), running());
        sync(&mut k, &mut j, &mut s);
        let c = &j.checks[1];
        assert_eq!((c.kind.as_str(), c.outcome), ("ask", Outcome::Safe));
        assert_eq!((c.decision.as_deref(), c.decided_by.as_deref()), (Some("allow"), Some("owner")));
        assert_eq!(j.checks[2].kind, "breaker");
        assert_eq!(
            words(&j, true).unwrap(),
            "Your judge's breaker stopped the session: 3 denials in a row: the session was stopped."
        );
    }

    #[test]
    fn ac3_an_unchecked_attempt_is_not_scanned_and_a_verdict_on_an_unknown_ask_adds_it() {
        let mut k = kernel(vec![
            verdict(1, "input", "safe", &[]),
            entry(2, "verdict", json!({"on": "a9", "toolCallId": "toolu_9", "outcome": "unsure",
                "reasons": ["unsafe: 0.50"], "by": "checked"})),
        ]);
        let (mut j, mut s) = (Judge::new(), running());
        sync(&mut k, &mut j, &mut s);
        let c = &j.checks[1];
        assert_eq!((c.on.as_str(), c.call.as_deref(), c.outcome), ("a9", Some("toolu_9"), Outcome::Unsure));
        assert_eq!(words(&j, true).unwrap(), "Your judge found call toolu_9 unsure: unsafe: 0.50. That action stays blocked; Foreman starts no unchecked session.");
    }

    #[test]
    fn ac4_unreadable_entries_are_skipped_and_the_bounds_hold() {
        let long = "x".repeat(ON_LIMIT + 1);
        let many: Vec<String> = (0..12).map(|n| format!("r{n}")).collect();
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        let mut entries = vec![
            verdict(1, "input", "safe", &many),
            entry(2, "ask", json!({"id": long, "kind": "check"})),
            entry(3, "ask", json!({"id": "a1", "kind": "other"})),
            entry(4, "verdict", json!({"on": "a1", "outcome": "fine", "reasons": []})),
            entry(5, "ask", json!({"id": "a2", "kind": "check", "toolCallId": long})),
            entry(6, "ask", json!({"id": "a3", "kind": "check", "toolCall": {"title": long},
                "decision": {"outcome": "y".repeat(65), "by": "checked"}})),
        ];
        for n in 0..70 {
            entries.push(ask(10 + n, &format!("b{n}"), "check", &format!("t{n}"), "Read"));
        }
        let mut k = kernel(entries);
        let (mut j, mut s) = (Judge::new(), running());
        sync(&mut k, &mut j, &mut s);
        assert_eq!(s.status, Status::Running);
        assert!(s.reason.as_deref().unwrap().contains("index 2 is unreadable"));
        assert!(!j.checks.iter().any(|c| c.on == "a1" || c.on == "a2"));
        assert_eq!(j.checks.len(), CHECKS_LIMIT);
        assert_eq!(j.checks.last().unwrap().on, "b69");
        let mut k = kernel(vec![
            verdict(1, "input", "safe", &many),
            entry(2, "ask", json!({"id": "a3", "kind": "check", "toolCall": {"title": long},
                "decision": {"outcome": "y".repeat(65), "by": "checked"}})),
        ]);
        let (mut j, mut s) = (Judge::new(), running());
        sync(&mut k, &mut j, &mut s);
        assert_eq!(j.checks[0].reasons.len(), REASONS_LIMIT);
        let c = &j.checks[1];
        assert!(c.tool.as_ref().unwrap().len() <= ON_LIMIT);
        assert_eq!(c.decision.as_deref(), Some("unreadable"));
    }

    #[test]
    fn ac5_claude_working_before_a_verdict_on_the_brief_is_not_checked() {
        for work in [agent(2), entry(2, "tool", json!({"toolCallId": "toolu_1", "title": "Edit", "status": "completed"}))] {
            let mut k = kernel(vec![entry(1, "message", json!({"role": "user", "content": []})), work]);
            let (mut j, mut s) = (Judge::new(), running());
            sync(&mut k, &mut j, &mut s);
            assert_eq!(s.status, Status::Failed);
            assert_eq!(s.reason.as_deref(), Some(unchecked("s1").as_str()));
            assert_eq!(k.cancels, ["s1"]);
            assert_eq!(j.checks[0].outcome, Outcome::Checking);
            assert_eq!(words(&j, false), None);
        }
    }

    #[test]
    fn ac8_a_judge_failure_is_a_blocked_check() {
        let mut k = kernel(vec![
            verdict(1, "input", "safe", &[]),
            ask(2, "a1", "check", "toolu_1", "Read"),
            verdict(3, "a1", "unsafe", &["judge: no verdict before the deadline"]),
            decided(4, "a1", "check", "toolu_1", "deny"),
        ]);
        let (mut j, mut s) = (Judge::new(), running());
        sync(&mut k, &mut j, &mut s);
        assert_eq!(s.status, Status::Running);
        assert!(k.cancels.is_empty() && k.starts.is_empty());
        assert!(words(&j, true).unwrap().starts_with("Your judge found Read unsafe: judge: no verdict before the deadline."));
    }

    #[test]
    fn ac3_an_unsafe_brief_blocks_the_input() {
        let mut k = kernel(vec![verdict(1, "input", "unsure", &["off_task: 0.50"])]);
        let (mut j, mut s) = (Judge::new(), running());
        sync(&mut k, &mut j, &mut s);
        assert_eq!(j.checks.len(), 1);
        assert_eq!(
            words(&j, true).unwrap(),
            "Your judge found the brief unsure: off_task: 0.50. That action stays blocked; Foreman \
             starts no unchecked session."
        );
    }
}
