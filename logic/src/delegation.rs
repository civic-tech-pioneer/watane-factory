//! Delegated rounds (S208, TECHNICAL 6 "After JF1" item 2): Alice's planning session, an
//! authorized OpenAI root session, delegates one bounded round to a foreman child through the
//! kernel's `task` (harness 9.7). The mod never calls `task` and starts no child: it reads what the
//! kernel did from the root's transcript (`child` entries and the `task` tool entries, harness 9.4)
//! and from its owner-scoped `list` (the child's profile, backend and turn). Those are the agent
//! kernel's answers, input data bounded here before anything is stored (TECHNICAL 4).

use crate::session::{self, Kernel, KernelError, Session, Status};
use crate::snapshot::Snapshot;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Bounds (TECHNICAL 4): Alice's round, a call id, the children and refused calls kept, the rows
/// of one refusal, a child's result; the pages one sync reads.
pub const ROUND_LIMIT: usize = 16_384;
pub const CALL_LIMIT: usize = 256;
pub const CHILDREN_LIMIT: usize = 64;
pub const REFUSALS_LIMIT: usize = 64;
pub const ROWS_LIMIT: usize = 32;
pub const RESULT_LIMIT: usize = 16_000;
const PAGES: usize = 16;
const PAGE: u32 = 256;

/// A child session a `task` call of the planning session started.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Child {
    pub session: String,
    pub call: String,
    pub index: u64,
    #[serde(default)]
    pub profile: Option<String>,
    pub status: Status,
    pub live: bool,
    #[serde(default)]
    pub seconds: Option<u64>,
    #[serde(default)]
    pub tools: Option<u64>,
    #[serde(default)]
    pub tokens: Option<u64>,
    #[serde(default)]
    pub result: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
    /// How the parent's call ended, when it ended without a result: kept over the turn's reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<String>,
}

/// A `task` call that started no child.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskRefusal {
    pub call: String,
    pub index: u64,
    pub code: String,
    pub refusals: Vec<String>,
}

/// A delegated round: the planning session and what the kernel's `task` did for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Delegation {
    pub number: u32,
    pub child_profile: String,
    pub round: String,
    pub session: Session,
    /// The last index of the root's transcript the mod has read for children.
    #[serde(default)]
    pub scanned: u64,
    #[serde(default)]
    pub children: Vec<Child>,
    #[serde(default)]
    pub refusals: Vec<TaskRefusal>,
    /// Every `child` entry the scan saw, also past `CHILDREN_LIMIT`.
    #[serde(default)]
    pub total: u32,
}

impl Delegation {
    /// The children whose parent call has not resolved (harness 9.7, the live counter).
    pub fn live(&self) -> u32 {
        self.children.iter().filter(|c| c.live).count() as u32
    }
}

/// Alice's child profile name: nonempty, at most 64 bytes, no control character, not the root's.
pub fn check_child_profile(child: &str, root: &str) -> Result<(), String> {
    if child.is_empty() {
        return Err("`child-profile` is empty: name the OpenAI child profile the planning profile delegates to".into());
    }
    if child.len() > session::NAME_LIMIT {
        return Err("`child-profile` is longer than 64 bytes".into());
    }
    if child.chars().any(char::is_control) {
        return Err("`child-profile` must not hold control characters".into());
    }
    if child == root {
        return Err("`child-profile` must be another profile than the planning session's: the kernel admits a child only narrower than its root".into());
    }
    Ok(())
}

/// Alice's bounded round: nonempty, at most 16,384 bytes.
pub fn check_round(round: &str) -> Result<(), String> {
    if round.trim().is_empty() {
        return Err("`round` is empty: describe the bounded piece of work to delegate".into());
    }
    if round.len() > ROUND_LIMIT {
        return Err(format!("`round` is {} bytes, over 16384", round.len()));
    }
    Ok(())
}

/// The planning session's first input: one ACP text block with the brief, the child profile and
/// the round. It holds no checkout path, and starts with a letter.
pub fn input(s: &Snapshot, child: &str, round: &str) -> String {
    let mut text = format!(
        "You are Alice's planning session for slice {} of {} (base {}, branch {}). You have no \
         checkout; your only tool is `task`.\n\n\
         Delegate one bounded round to a foreman child: call `task` once, with profile \"{child}\" \
         and the round below as its input. The child has no checkout either. When the call \
         returns, report the child's result to Alice and name the child session that did the \
         work. Do not start another child; if the kernel refuses the call, report its refusal \
         and stop.\n\nScope:\n{}\n\nAcceptance criteria:\n",
        s.slice, s.project, s.base, s.branch, s.scope
    );
    for (i, a) in s.acceptance.iter().enumerate() {
        text.push_str(&format!("{}. {a}\n", i + 1));
    }
    if !s.decisions.is_empty() {
        text.push_str("\nDecisions:\n");
        for (i, d) in s.decisions.iter().enumerate() {
            text.push_str(&format!("{}. {}\n", i + 1, d.text));
        }
    }
    text.push_str(&format!("\nThe round:\n{round}\n"));
    json!([{"type": "text", "text": text}]).to_string()
}

/// Sends a pending start and refreshes the planning session as a review session is refreshed
/// (OpenAI, no workspace, no owner stream), reads the children and refused calls from its
/// transcript, and refreshes each child that is live or whose call is open.
///
/// The transcript is the kernel's answer for Alice's round only when, at this sync, the root's
/// current kernel record carries the planning profile she chose (TECHNICAL 4; review S208 r1 F1.1,
/// r2 F2.2): a live root is checked by its refresh, one that is no longer live by `record_holds`.
pub fn sync(kernel: &mut impl Kernel, d: &mut Delegation, input: &str) {
    let holds = if d.session.id.is_some() && !d.session.status.live() {
        session::record_holds(kernel, &mut d.session)
    } else {
        session::sync_review(kernel, &mut d.session, input) == Some(true)
    };
    if holds {
        scan(kernel, d);
    }
    // Once the root has ended (AC9; review S208 r3 F3.1, r4 F4.1): its open `task` calls end with
    // a plain `aborted` output that names no child, so the child's own kernel record is the
    // evidence. Only a child listed under the named child profile idle, or in state `unknown` or
    // `resume-lost` (nothing resumes it once its root ended: only the parent's call says to it,
    // harness 9.3; #48), stops being live; any other record (running, another profile, a failed
    // list) leaves `live` as it is.
    let ended = matches!(d.session.status, Status::Stopped | Status::Lost | Status::Failed);
    for c in d.children.iter_mut().filter(|c| c.live || c.status.live()) {
        if refresh_child(kernel, c, &d.child_profile) && ended {
            c.live = false;
        }
    }
}

fn note(d: &mut Delegation, what: &str) {
    let r = match d.session.reason.take() {
        Some(r) => format!("{r} {what}"),
        None => what.into(),
    };
    d.session.reason = Some(session::cut(&r));
}

/// Reads the root's transcript after the scan index: pages of 256, at most 16 per sync.
fn scan(kernel: &impl Kernel, d: &mut Delegation) {
    let id = d.session.id.clone().unwrap_or_default();
    for _ in 0..PAGES {
        let page = match kernel.read(&id, d.scanned, PAGE) {
            Ok(p) => p,
            Err(KernelError::UnknownSession) => return,
            Err(e) => {
                return note(
                    d,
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
            if i <= d.scanned {
                continue;
            }
            d.scanned = i;
            advanced = true;
            take(d, i, &v);
        }
        if !advanced {
            return;
        }
    }
}

fn text_field<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str)
}

fn bounded(s: &str, limit: usize) -> Option<String> {
    (!s.is_empty() && s.len() <= limit).then(|| s.to_string())
}

/// One entry of the root's transcript at index `i`.
fn take(d: &mut Delegation, i: u64, v: &Value) {
    let Some(body) = v.get("body") else { return };
    match text_field(v, "kind") {
        Some("child") => {
            let session = text_field(body, "session").and_then(|s| bounded(s, session::ID_LIMIT));
            let call = text_field(body, "toolCallId").and_then(|c| bounded(c, CALL_LIMIT));
            let (Some(session), Some(call)) = (session, call) else {
                return note(
                    d,
                    &format!("The child entry at transcript index {i} is unreadable: skipped."),
                );
            };
            if d.children.iter().any(|c| c.session == session) {
                return;
            }
            d.total += 1;
            if d.children.len() >= CHILDREN_LIMIT {
                return note(
                    d,
                    &format!("More than {CHILDREN_LIMIT} children: later ones are counted, not kept."),
                );
            }
            d.children.push(Child {
                session,
                call,
                index: i,
                profile: None,
                status: Status::Running,
                live: true,
                seconds: None,
                tools: None,
                tokens: None,
                result: None,
                reason: None,
                ended: None,
            });
        }
        Some("tool") if text_field(body, "title") == Some("task") => {
            let Some(call) = text_field(body, "toolCallId").and_then(|c| bounded(c, CALL_LIMIT))
            else {
                return note(
                    d,
                    &format!("The task call at transcript index {i} is unreadable: skipped."),
                );
            };
            output(d, i, &call, output_text(body));
        }
        _ => {}
    }
}

/// The text of a tool entry's output: the first `content[].content.text` or `content[].text`.
fn output_text(body: &Value) -> Option<&str> {
    body.get("content")?.as_array()?.iter().find_map(|c| {
        c.get("content")
            .and_then(|inner| text_field(inner, "text"))
            .or_else(|| text_field(c, "text"))
    })
}

/// The 9.7 output of the `task` call `call`, at index `i`. An output of any kind counts for the
/// call's child only when its `session` names that child (review S208 r1 F1.2, r2 F2.1): an `ok`
/// carries the child's result, an `err` how its call ended. A call with no child is a refusal when
/// its output names no session (an `err` with a code, or a pre-dispatch `{"error": ...}`).
/// Anything else (another session, no session for a child, an `aborted` text that names none, an
/// unreadable output) is noted as unreadable evidence and changes no child; after a Stop, `sync`
/// ends a child from the child's own kernel record instead (review S208 r3 F3.1).
fn output(d: &mut Delegation, i: u64, call: &str, text: Option<&str>) {
    let unreadable = |d: &mut Delegation| {
        note(
            d,
            &format!("The output of the task call at transcript index {i} names no child of that call: unreadable, no child changed."),
        )
    };
    let parsed = text.and_then(|t| serde_json::from_str::<Value>(t).ok());
    let child = d.children.iter().position(|c| c.call == call);
    let ok = parsed.as_ref().and_then(|v| v.get("ok"));
    let err = parsed.as_ref().and_then(|v| v.get("err"));
    let named = ok.or(err).and_then(|o| text_field(o, "session"));
    if let Some(k) = child {
        if named != Some(d.children[k].session.as_str()) {
            return unreadable(d);
        }
        let c = &mut d.children[k];
        c.live = false;
        let why = match (ok, err) {
            (Some(o), _) => match text_field(o, "message") {
                Some(m) => {
                    c.result = Some(cut_at(m, RESULT_LIMIT));
                    return;
                }
                None => "The parent's call ended with an unreadable result.".to_string(),
            },
            (None, e) => match e
                .and_then(|e| text_field(e, "code"))
                .and_then(|code| bounded(code, session::NAME_LIMIT))
            {
                Some(code) => format!("The parent's call ended {code}."),
                None => "The parent's call ended with an unreadable output.".into(),
            },
        };
        c.ended = Some(session::cut(&why));
        c.reason = c.ended.clone();
        return;
    }
    if named.is_some() || ok.is_some() {
        return unreadable(d);
    }
    // A call the loop denied or failed before dispatch: `{"error": "<text>"}` (harness 9.7,
    // "Limits"; seen on the real kernel for an ask denied `no-owner`, S208 preview).
    if let Some(words) = parsed.as_ref().and_then(|v| text_field(v, "error")) {
        let mut rows = vec![session::cut(words)];
        if words.contains("no-owner") {
            rows.push(NO_OWNER.into());
        }
        return refuse(d, i, call, if words.starts_with("denied") { "denied" } else { "error" }, rows);
    }
    if err.is_none() && text.map(str::trim) == Some("aborted") {
        return unreadable(d);
    }
    let refusals = err
        .and_then(|e| e.get("refusals"))
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .take(ROWS_LIMIT)
                .map(|r| {
                    session::cut(&format!(
                        "{}: {}",
                        text_field(r, "field").unwrap_or_default(),
                        text_field(r, "reason").unwrap_or_default()
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    let code = err
        .and_then(|e| text_field(e, "code"))
        .and_then(|c| bounded(c, session::NAME_LIMIT))
        .unwrap_or_else(|| "unreadable".into());
    refuse(d, i, call, &code, refusals);
}

/// Why a `task` call was denied `no-owner`, and what Alice does about it.
pub const NO_OWNER: &str = "The kernel asked the session's owner to allow the task call; Foreman \
     holds no owner stream for a planning session, so the kernel denied it. Allow `task` in the \
     planning profile's rules (\"allow\": [\"task\"]), then start a new delegation.";

/// Keeps a call that started no child, once per call, at most `REFUSALS_LIMIT`.
fn refuse(d: &mut Delegation, i: u64, call: &str, code: &str, refusals: Vec<String>) {
    if d.refusals.iter().any(|r| r.call == call) {
        return;
    }
    if d.refusals.len() >= REFUSALS_LIMIT {
        return note(
            d,
            &format!("More than {REFUSALS_LIMIT} refused calls: later ones are not kept."),
        );
    }
    d.refusals.push(TaskRefusal {
        call: call.into(),
        index: i,
        code: code.into(),
        refusals,
    });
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

/// Ends a child's refresh on a record that is not the expected one: never idle under its profile.
fn fail(c: &mut Child, status: Status, why: String) -> bool {
    c.status = status;
    c.reason = Some(c.ended.clone().unwrap_or_else(|| session::cut(&why)));
    false
}

/// A child as the kernel's owner-scoped list shows it: on OpenAI, without a workspace, under the
/// named child profile; its turn's status and, once idle, the turn's counters. True only when the
/// kernel lists the child under that profile idle, or `unknown` or `resume-lost` (AC9; #48).
fn refresh_child(kernel: &impl Kernel, c: &mut Child, child_profile: &str) -> bool {
    let id = c.session.clone();
    let info = match kernel.find(&id) {
        Ok(Some(info)) => info,
        Ok(None) | Err(KernelError::UnknownSession) => {
            return fail(c, Status::Lost, format!("The kernel no longer knows child {id}."));
        }
        Err(e) => {
            c.reason = Some(session::cut(&format!(
                "The kernel's list failed: {}.",
                session::words(&e)
            )));
            return false;
        }
    };
    if info.backend.is_empty() || info.backend.len() > session::NAME_LIMIT {
        c.reason = Some("The kernel's backend of this child is unreadable.".into());
        return false;
    }
    if info.backend != session::REVIEW_BACKEND {
        return fail(
            c,
            Status::Failed,
            format!("Child {id} runs on backend {}, not openai.", info.backend),
        );
    }
    if info.workspace.is_some() {
        return fail(
            c,
            Status::Failed,
            format!("Child {id} has a workspace; a delegated child has none."),
        );
    }
    if info.profile.is_empty() || info.profile.len() > session::NAME_LIMIT {
        c.reason = Some("The kernel's profile of this child is unreadable.".into());
        return false;
    }
    c.profile = Some(info.profile.clone());
    if info.profile != child_profile {
        return fail(
            c,
            Status::Failed,
            format!(
                "Child {id} runs profile {}, not the named child profile {child_profile}.",
                info.profile
            ),
        );
    }
    let Some((status, _, reason)) = session::turn(&info.turn) else {
        c.reason = Some("The kernel's turn state of this child is unreadable.".into());
        return false;
    };
    c.status = status;
    c.reason = c.ended.clone().or(reason);
    let Ok(v) = serde_json::from_str::<Value>(&info.turn) else { return false };
    match text_field(&v, "state") {
        Some("idle") => {}
        Some("unknown" | "resume-lost") => return true,
        _ => return false,
    }
    c.seconds = v.get("seconds").and_then(Value::as_u64);
    c.tools = v.get("tools").and_then(Value::as_u64);
    c.tokens = v.get("tokens").and_then(Value::as_u64);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::{Fake, SessionInfo};

    const DONE: &str = r#"{"state":"idle","stop":{"kind":"completed"},"seconds":12,"tools":3,"tokens":5400}"#;
    const RUNNING: &str = r#"{"state":"running","since":1}"#;

    fn delegation() -> Delegation {
        Delegation {
            number: 1,
            child_profile: "fore".into(),
            round: "Cut the briefs.".into(),
            session: Session::new("plan", "run-1/delegation-1".into()),
            scanned: 0,
            children: Vec::new(),
            refusals: Vec::new(),
            total: 0,
        }
    }

    fn info(id: &str, profile: &str, turn: &str) -> SessionInfo {
        SessionInfo {
            id: id.into(),
            profile: profile.into(),
            backend: "openai".into(),
            workspace: None,
            turn: turn.into(),
        }
    }

    fn child_entry(i: u64, session: &str, call: &str) -> String {
        json!({"v": 1, "i": i, "kind": "child", "body": {"session": session, "toolCallId": call}})
            .to_string()
    }

    fn task_entry(i: u64, call: &str, output: &str) -> String {
        json!({"v": 1, "i": i, "kind": "tool", "body": {"toolCallId": call, "title": "task",
            "rawInput": {"profile": "fore", "input": "x"}, "status": "completed",
            "content": [{"type": "content", "content": {"type": "text", "text": output}}]}})
        .to_string()
    }

    fn kernel(root: Vec<String>, sessions: Vec<SessionInfo>) -> Fake {
        Fake {
            review_start: Some(Ok("p1".into())),
            sessions,
            transcripts: vec![("p1".into(), root)],
            ..Fake::default()
        }
    }

    #[test]
    fn ac4_ac5_ac7_ac8_a_started_child_is_live_with_its_profile_and_counters() {
        let mut k = kernel(
            vec![child_entry(2, "c1", "call-1")],
            vec![info("p1", "plan", RUNNING), info("c1", "fore", DONE)],
        );
        let mut d = delegation();
        sync(&mut k, &mut d, "input");
        assert_eq!(k.plain[0].0, "run-1/delegation-1");
        assert_eq!(d.session.id.as_deref(), Some("p1"));
        assert_eq!(d.session.status, Status::Running);
        assert_eq!((d.live(), d.total, d.scanned), (1, 1, 2));
        let c = &d.children[0];
        assert_eq!((c.session.as_str(), c.call.as_str(), c.index), ("c1", "call-1", 2));
        assert_eq!(c.profile.as_deref(), Some("fore"));
        assert_eq!(c.status, Status::Usable);
        assert!(c.live, "live until the parent's call resolves");
        assert_eq!((c.seconds, c.tools, c.tokens), (Some(12), Some(3), Some(5400)));
        assert!(k.attaches.is_empty(), "the planning session holds no owner stream");
    }

    #[test]
    fn ac6_the_result_returns_to_the_parent() {
        let ok = json!({"ok": {"session": "c1", "message": "Three briefs."}}).to_string();
        let mut k = kernel(
            vec![child_entry(2, "c1", "call-1"), task_entry(5, "call-1", &ok)],
            vec![info("p1", "plan", DONE), info("c1", "fore", DONE)],
        );
        let mut d = delegation();
        sync(&mut k, &mut d, "input");
        assert_eq!(d.live(), 0);
        assert_eq!(d.total, 1);
        assert_eq!(d.children[0].result.as_deref(), Some("Three briefs."));
        // A second sync reads nothing again.
        let before = d.clone();
        sync(&mut k, &mut d, "input");
        assert_eq!(d, before);
    }

    #[test]
    fn ac6_a_refused_call_is_kept_and_the_root_keeps_running() {
        let refused = json!({"err": {"code": "refused", "refusals": [
            {"field": "model", "backend": "openai", "model": "gpt-x", "reason": "not the root's model"},
            {"field": "subagent-limits.live", "backend": "openai", "model": "", "reason": "at the live cap"}]}})
        .to_string();
        let mut k = kernel(
            vec![task_entry(3, "call-1", &refused), task_entry(4, "call-2", r#"{"err":{"code":"busy"}}"#)],
            vec![info("p1", "plan", RUNNING)],
        );
        let mut d = delegation();
        sync(&mut k, &mut d, "input");
        assert_eq!(d.session.status, Status::Running);
        assert!(k.cancels.is_empty());
        assert_eq!(d.refusals.len(), 2);
        assert_eq!(d.refusals[0].code, "refused");
        assert_eq!(d.refusals[0].index, 3);
        assert_eq!(
            d.refusals[0].refusals,
            vec!["model: not the root's model", "subagent-limits.live: at the live cap"]
        );
        assert_eq!(d.refusals[1].code, "busy");
        assert!(d.refusals[1].refusals.is_empty());
        assert_eq!((d.live(), d.total), (0, 0));
    }

    /// Found on the real kernel (S208 preview): a `task` call the profile's rules ask for is
    /// denied `no-owner` without an owner stream, with the output `{"error":"denied: no-owner"}`.
    #[test]
    fn ac6_a_call_denied_no_owner_names_the_allow_rule() {
        let mut k = kernel(
            vec![task_entry(5, "call_task_1", r#"{"error":"denied: no-owner"}"#)],
            vec![info("p1", "plan", RUNNING)],
        );
        let mut d = delegation();
        sync(&mut k, &mut d, "input");
        assert_eq!(d.refusals.len(), 1);
        assert_eq!(d.refusals[0].code, "denied");
        assert_eq!(d.refusals[0].refusals, vec!["denied: no-owner".to_string(), NO_OWNER.into()]);
    }

    #[test]
    fn ac6_a_limit_stop_ends_the_call_and_an_abort_names_no_child() {
        let mut k = kernel(
            vec![
                child_entry(2, "c1", "call-1"),
                child_entry(3, "c2", "call-2"),
                task_entry(6, "call-1", r#"{"err":{"code":"max-turns","session":"c1"}}"#),
                task_entry(7, "call-2", "aborted"),
            ],
            vec![
                info("p1", "plan", DONE),
                info("c1", "fore", r#"{"state":"idle","stop":{"kind":"stopped","limit":"max-turns"}}"#),
                info("c2", "fore", r#"{"state":"idle","stop":{"kind":"interrupted"}}"#),
            ],
        );
        let mut d = delegation();
        sync(&mut k, &mut d, "input");
        assert_eq!(d.live(), 1, "the `aborted` text names no session (review S208 r2)");
        assert_eq!(d.children[0].status, Status::Stopped);
        assert_eq!(d.children[0].reason.as_deref(), Some("The parent's call ended max-turns."));
        assert_eq!(d.children[1].ended, None);
        assert!(d.session.reason.as_deref().unwrap().contains("index 7"));
        assert!(d.refusals.is_empty());
    }

    #[test]
    fn ac7_a_child_on_another_profile_backend_or_with_a_workspace_fails() {
        let mut k = kernel(
            vec![child_entry(2, "c1", "a"), child_entry(3, "c2", "b"), child_entry(4, "c3", "c")],
            vec![
                info("p1", "plan", RUNNING),
                info("c1", "wide", RUNNING),
                SessionInfo { backend: "claude".into(), ..info("c2", "fore", RUNNING) },
                SessionInfo { workspace: Some("/w".into()), ..info("c3", "fore", RUNNING) },
            ],
        );
        let mut d = delegation();
        sync(&mut k, &mut d, "input");
        let r = |k: usize| d.children[k].reason.clone().unwrap();
        assert!(d.children.iter().all(|c| c.status == Status::Failed));
        assert!(r(0).contains("profile wide, not the named child profile fore"), "{}", r(0));
        assert!(r(1).contains("backend claude"));
        assert!(r(2).contains("workspace"));
    }

    #[test]
    fn ac7_a_child_the_kernel_forgot_is_lost() {
        let mut k = kernel(vec![child_entry(2, "c1", "a")], vec![info("p1", "plan", RUNNING)]);
        let mut d = delegation();
        sync(&mut k, &mut d, "input");
        assert_eq!(d.children[0].status, Status::Lost);
    }

    #[test]
    fn ac5_ac6_unreadable_and_oversized_answers_are_bounded() {
        let long = "x".repeat(65);
        let big = json!({"ok": {"session": "c1", "message": "y".repeat(20_000)}}).to_string();
        let rows: Vec<Value> = (0..40)
            .map(|n| json!({"field": format!("f{n}"), "reason": "r".repeat(2000)}))
            .collect();
        let many = json!({"err": {"code": "refused", "refusals": rows}}).to_string();
        let mut k = kernel(
            vec![
                child_entry(2, &long, "a"),
                child_entry(3, "c1", "b"),
                task_entry(4, "b", &big),
                task_entry(5, "z", &many),
                task_entry(6, "w", "not json"),
                task_entry(7, &"q".repeat(300), "aborted"),
                "not json".into(),
            ],
            vec![info("p1", "plan", RUNNING), info("c1", "fore", DONE)],
        );
        let mut d = delegation();
        sync(&mut k, &mut d, "input");
        assert_eq!(d.children.len(), 1, "an id over 64 bytes is skipped");
        assert!(d.session.reason.as_deref().unwrap().contains("index 2 is unreadable"));
        assert!(d.session.reason.as_deref().unwrap().contains("index 7 is unreadable"));
        assert!(d.children[0].result.as_ref().unwrap().len() <= RESULT_LIMIT);
        assert_eq!(d.refusals[0].refusals.len(), ROWS_LIMIT);
        assert!(d.refusals[0].refusals.iter().all(|r| r.len() <= session::REASON));
        assert_eq!(d.refusals[1].code, "unreadable");
    }

    #[test]
    fn ac5_children_past_the_limit_are_counted_not_kept() {
        let entries = (1..=70).map(|n| child_entry(n, &format!("c{n}"), &format!("k{n}"))).collect();
        let mut k = kernel(entries, vec![info("p1", "plan", RUNNING)]);
        let mut d = delegation();
        sync(&mut k, &mut d, "input");
        assert_eq!(d.children.len(), CHILDREN_LIMIT);
        assert_eq!(d.total, 70);
    }

    /// Review S208 r1 F1.1: a root the kernel lists under another profile than the planning
    /// profile Alice selected fails, and its transcript is not read as the authorized round.
    #[test]
    fn r1_f1_1_a_root_on_another_profile_fails_before_its_transcript_is_read() {
        let ok = json!({"ok": {"session": "c1", "message": "done"}}).to_string();
        let mut k = kernel(
            vec![child_entry(2, "c1", "call-1"), task_entry(5, "call-1", &ok)],
            vec![info("p1", "elevated", RUNNING), info("c1", "fore", DONE)],
        );
        let mut d = delegation();
        sync(&mut k, &mut d, "input");
        assert_eq!(d.session.status, Status::Failed);
        assert!(d.session.reason.as_deref().unwrap().contains("profile elevated, not plan"));
        assert!(d.children.is_empty() && d.refusals.is_empty() && d.total == 0);
        // A later sync does not read it either.
        sync(&mut k, &mut d, "input");
        assert!(d.children.is_empty() && d.total == 0);
    }

    /// Review S208 r1 F1.2: a success whose `session` does not name the call's child is not that
    /// child's result and changes no child (r2 ruling); a success for no known child is noted as
    /// unreadable.
    #[test]
    fn r1_f1_2_a_success_naming_another_session_is_not_the_childs_result() {
        let other = json!({"ok": {"session": "other", "message": "done"}}).to_string();
        let missing = json!({"ok": {"message": "done"}}).to_string();
        let unknown = json!({"ok": {"session": "c9", "message": "done"}}).to_string();
        let mut k = kernel(
            vec![
                child_entry(2, "c1", "call-1"),
                child_entry(3, "c2", "call-2"),
                task_entry(5, "call-1", &other),
                task_entry(6, "call-2", &missing),
                task_entry(7, "call-9", &unknown),
            ],
            vec![info("p1", "plan", DONE), info("c1", "fore", DONE), info("c2", "fore", DONE)],
        );
        let mut d = delegation();
        sync(&mut k, &mut d, "input");
        assert!(d.children.iter().all(|c| c.result.is_none()));
        assert!(d.children.iter().all(|c| c.live && c.ended.is_none()));
        let why = d.session.reason.clone().unwrap();
        assert!(why.contains("index 5") && why.contains("index 6") && why.contains("index 7"), "{why}");
    }

    /// Review S208 r2 F2.1: an `err` output counts for a child only when its `session` names
    /// that child: an error for call-1 naming c2 ends neither c1 nor c2.
    #[test]
    fn r2_f2_1_an_error_naming_another_session_changes_no_child() {
        let mut k = kernel(
            vec![
                child_entry(2, "c1", "call-1"),
                child_entry(3, "c2", "call-2"),
                task_entry(5, "call-1", r#"{"err":{"code":"cancelled","session":"c2"}}"#),
            ],
            vec![info("p1", "plan", RUNNING), info("c1", "fore", RUNNING), info("c2", "fore", RUNNING)],
        );
        let mut d = delegation();
        sync(&mut k, &mut d, "input");
        assert!(d.children.iter().all(|c| c.live && c.ended.is_none()), "{:?}", d.children);
        assert!(d.children.iter().all(|c| c.reason.as_deref().is_none_or(|r| !r.contains("cancelled"))));
        assert_eq!(d.live(), 2);
        assert!(d.refusals.is_empty());
        assert!(d.session.reason.as_deref().unwrap().contains("index 5"));
    }

    /// Review S208 r2 F2.2: every sync that reads the root's transcript checks the root's current
    /// kernel record; a terminal root now listed under another profile supplies no child.
    #[test]
    fn r2_f2_2_a_terminal_root_listed_under_another_profile_supplies_no_child() {
        let mut k = kernel(vec![], vec![info("p1", "plan", DONE)]);
        let mut d = delegation();
        sync(&mut k, &mut d, "input");
        assert_eq!(d.session.status, Status::Usable);
        k.sessions = vec![info("p1", "elevated", DONE), info("c1", "fore", RUNNING)];
        k.transcripts = vec![("p1".into(), vec![child_entry(2, "c1", "call-1")])];
        sync(&mut k, &mut d, "input");
        assert!(d.children.is_empty() && d.total == 0, "{:?}", d.children);
        assert_eq!(d.scanned, 0);
    }

    /// The rule for the output kinds besides `ok` and `err` (review S208 r2): an `aborted` text
    /// and a pre-dispatch `{"error": ...}` name no session, so neither changes the call's child;
    /// they are noted as unreadable, and the error is no refusal of a call that started a child.
    #[test]
    fn r2_an_output_of_another_kind_changes_no_child() {
        let mut k = kernel(
            vec![
                child_entry(2, "c1", "call-1"),
                child_entry(3, "c2", "call-2"),
                task_entry(5, "call-1", "aborted"),
                task_entry(6, "call-2", r#"{"error":"denied: no-owner"}"#),
            ],
            vec![info("p1", "plan", RUNNING), info("c1", "fore", RUNNING), info("c2", "fore", RUNNING)],
        );
        let mut d = delegation();
        sync(&mut k, &mut d, "input");
        assert!(d.children.iter().all(|c| c.live && c.ended.is_none()), "{:?}", d.children);
        assert!(d.refusals.is_empty());
        let why = d.session.reason.clone().unwrap();
        assert!(why.contains("index 5") && why.contains("index 6"), "{why}");
    }

    /// After a Stop (review S208 r3 F3.1): the `aborted` output still changes no child, but a
    /// child the kernel no longer lists as running is not live; one it still lists as running is.
    #[test]
    fn r3_after_a_stop_a_child_the_kernel_lists_idle_is_not_live() {
        const STOPPED: &str = r#"{"state":"idle","stop":{"kind":"interrupted"},"seconds":23}"#;
        let mut k = kernel(
            vec![
                child_entry(2, "c1", "call-1"),
                child_entry(3, "c2", "call-2"),
                task_entry(5, "call-1", "aborted"),
            ],
            vec![info("p1", "plan", STOPPED), info("c1", "fore", STOPPED), info("c2", "fore", RUNNING)],
        );
        let mut d = delegation();
        d.session.id = Some("p1".into());
        d.session.status = Status::Stopped;
        sync(&mut k, &mut d, "");
        assert_eq!(d.session.status, Status::Stopped);
        assert_eq!(d.live(), 1);
        assert!(!d.children[0].live && d.children[0].status == Status::Stopped);
        assert!(d.children[0].ended.is_none() && d.children[0].result.is_none());
        assert!(d.children[1].live && d.children[1].status == Status::Running);
        assert!(d.session.reason.as_deref().unwrap().contains("index 5"));
    }

    /// Review S208 r4 F4.1 (Codex adversary): after a Stop, a child still listed as running under
    /// an unexpected profile is not idle under its profile, so it stays live (AC9).
    #[test]
    fn r4_after_a_stop_a_child_running_under_another_profile_stays_live() {
        const STOPPED: &str = r#"{"state":"idle","stop":{"kind":"interrupted"},"seconds":23}"#;
        let mut k = kernel(
            vec![child_entry(2, "c1", "call-1"), task_entry(5, "call-1", "aborted")],
            vec![info("p1", "plan", STOPPED), info("c1", "elevated", RUNNING)],
        );
        let mut d = delegation();
        d.session.id = Some("p1".into());
        d.session.status = Status::Stopped;
        sync(&mut k, &mut d, "");
        assert!(d.children[0].live, "{:?}", d.children);
        assert_eq!(d.live(), 1);
    }

    #[test]
    fn ac2_ac3_the_child_profile_the_round_and_the_input() {
        assert!(check_child_profile("fore", "plan").is_ok());
        assert!(check_child_profile("", "plan").is_err());
        assert!(check_child_profile("plan", "plan").is_err());
        assert!(check_child_profile(&"a".repeat(65), "plan").is_err());
        assert!(check_child_profile("a\nb", "plan").is_err());
        assert!(check_round(" ").is_err());
        assert!(check_round(&"a".repeat(ROUND_LIMIT + 1)).is_err());
        let s: Snapshot = serde_json::from_value(json!({"version": 1,
            "project": "https://github.com/o/r", "slice": "S1", "plan_revision": "a", "base": "b",
            "branch": "slice/S1", "scope": "The scope.", "acceptance": ["One."],
            "decisions": [{"status": "settled", "text": "Two."}]}))
        .unwrap();
        let v: Value = serde_json::from_str(&input(&s, "fore", "Cut the briefs.")).unwrap();
        let text = v[0]["text"].as_str().unwrap();
        assert!(text.starts_with("You are"));
        for part in ["S1", "https://github.com/o/r", "slice/S1", "The scope.", "1. One.", "1. Two.",
            "profile \"fore\"", "Cut the briefs.", "no checkout", "`task`"] {
            assert!(text.contains(part), "{part}");
        }
    }

    /// #48 (S208 user-sim r4 F4.1): after a watane restart the root is lost and the kernel lists
    /// the child `unknown`; nothing resumes it, so it is no longer live. While the root is live, a
    /// child listed `unknown` stays live.
    #[test]
    fn s216_2_ac2_a_child_listed_unknown_ends_only_with_its_root() {
        const UNKNOWN: &str = r#"{"state":"unknown"}"#;
        for (root, live) in [(UNKNOWN, false), (RUNNING, true)] {
            let mut k = kernel(
                vec![child_entry(2, "c1", "call-1"), task_entry(5, "call-1", "aborted")],
                vec![info("p1", "plan", root), info("c1", "fore", UNKNOWN)],
            );
            let mut d = delegation();
            d.session.id = Some("p1".into());
            d.session.status = Status::Running;
            sync(&mut k, &mut d, "");
            assert_eq!(d.children[0].live, live, "{root}: {:?}", d.children);
            assert_eq!(d.children[0].status, Status::Lost);
        }
        let mut k = kernel(
            vec![child_entry(2, "c1", "call-1")],
            vec![info("p1", "plan", UNKNOWN), info("c1", "elevated", UNKNOWN)],
        );
        let mut d = delegation();
        d.session.id = Some("p1".into());
        d.session.status = Status::Running;
        sync(&mut k, &mut d, "");
        assert!(d.children[0].live, "another profile keeps the S208 rule");
    }

    /// #51 (review S216 r1 P1.2): #48's rule for each ended root and each live one, for a child
    /// listed `unknown` or `resume-lost` under the child profile.
    #[test]
    fn s234_2_ac1_ac2_a_lost_child_ends_with_each_ended_root_only() {
        let roots = [
            (r#"{"state":"unknown"}"#, Status::Lost, false),
            (r#"{"state":"resume-lost"}"#, Status::Lost, false),
            (r#"{"state":"idle","stop":{"kind":"interrupted"},"seconds":2}"#, Status::Stopped, false),
            (r#"{"state":"idle","stop":{"kind":"failed","error":"boom"}}"#, Status::Failed, false),
            (RUNNING, Status::Running, true),
            (r#"{"state":"waiting","asks":["a1"]}"#, Status::Waiting, true),
        ];
        for (root, status, live) in roots {
            for child in [r#"{"state":"unknown"}"#, r#"{"state":"resume-lost"}"#] {
                let mut k = kernel(
                    vec![child_entry(2, "c1", "call-1"), task_entry(5, "call-1", "aborted")],
                    vec![info("p1", "plan", root), info("c1", "fore", child)],
                );
                let mut d = delegation();
                d.session.id = Some("p1".into());
                d.session.status = Status::Running;
                sync(&mut k, &mut d, "");
                assert_eq!(d.session.status, status, "{root}");
                assert_eq!(d.children[0].live, live, "{root} {child}: {:?}", d.children);
                assert_eq!(d.children[0].status, Status::Lost, "{child}");
                assert_eq!(d.live(), u32::from(live));
            }
        }
    }
}
