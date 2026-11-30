//! The implementer and review sessions through the agent kernel, `mods:agent@0.1.0/sessions`
//! (TECHNICAL 1.2, 2): the kernel as the logic uses it, the brief and the review input sent as a
//! session's first input, and the kernel's answers read as input data, bounded before anything is
//! stored (TECHNICAL 4).

use crate::evidence::{Evidence, Outcome};
use crate::snapshot::Snapshot;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// A profile as the kernel's `profiles()` lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileInfo {
    pub name: String,
    pub backend: String,
    pub model: Option<String>,
}

/// One refusal of the kernel's `check` or `refused` error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub field: String,
    pub reason: String,
}

/// A session of the kernel's owner-scoped `list`: its backend and its turn JSON (harness 9.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionInfo {
    pub id: String,
    /// The profile the session runs under: a delegated child's is its admitted child profile.
    pub profile: String,
    pub backend: String,
    /// The session's workspace folder, if it has one; a reviewer has none.
    pub workspace: Option<String>,
    pub turn: String,
}

/// A page of a transcript: the entries (JSON text) and the session's high-water index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub entries: Vec<String>,
    pub last: u64,
}

/// A kernel error: `unknown-session` matters to the foreman; any other is shown in its words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KernelError {
    UnknownSession,
    Other(String),
}

/// The calls of `mods:agent/sessions` the foreman makes; the mod's import in lib.rs, a fake in
/// unit tests.
pub trait Kernel {
    fn profiles(&self) -> Vec<ProfileInfo>;
    fn check(&self, profile: &str, overlay: &str) -> Vec<Refusal>;
    /// A session without a folder: the reviewer's (TECHNICAL 2).
    fn start(
        &mut self,
        key: &str,
        profile: &str,
        overlay: &str,
        input: &str,
    ) -> Result<String, KernelError>;
    fn start_in_folder(
        &mut self,
        key: &str,
        profile: &str,
        overlay: &str,
        input: &str,
        folder: &str,
    ) -> Result<String, KernelError>;
    /// The session in the caller's owner-scoped list, if it is there.
    fn find(&self, session: &str) -> Result<Option<SessionInfo>, KernelError>;
    fn read(&self, session: &str, after: u64, max: u32) -> Result<Page, KernelError>;
    fn answer(
        &mut self,
        session: &str,
        key: &str,
        ask: &str,
        decision: &str,
    ) -> Result<(), KernelError>;
    fn interrupt(&mut self, session: &str) -> Result<(), KernelError>;
    fn cancel(&mut self, session: &str);
    /// More input for the session under its request key: an excerpt Alice adds to a review.
    fn say(&mut self, session: &str, key: &str, input: &str) -> Result<u64, KernelError>;
    /// Opens the owner's live stream of the session after index `after` (paging past a `behind`)
    /// and returns its id. While it is open the kernel sends tool asks to the owner; without it
    /// it denies each one `no-owner` (harness 9.6).
    fn attach(&mut self, session: &str, after: u64) -> Result<String, KernelError>;
    /// Ends this mod's own stream (`streams.cancel`).
    fn release(&mut self, stream: &str);
}

/// The status of an implementer session as the foreman last recorded it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// The start and its key are stored; the session id is not known yet.
    Starting,
    Running,
    /// A tool ask is open.
    Waiting,
    /// The turn completed.
    Usable,
    /// Interrupted, stopped at a limit, or stopped by Alice.
    Stopped,
    Failed,
    /// The kernel no longer knows the session, or a restart left it unknown.
    Lost,
}

impl Status {
    /// Starting, running or waiting: not reconciled, or live.
    pub fn live(self) -> bool {
        matches!(self, Status::Starting | Status::Running | Status::Waiting)
    }

    pub fn word(self) -> &'static str {
        match self {
            Status::Starting => "starting",
            Status::Running => "running",
            Status::Waiting => "waiting",
            Status::Usable => "usable",
            Status::Stopped => "stopped",
            Status::Failed => "failed",
            Status::Lost => "lost",
        }
    }
}

/// The session of an implementer attempt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    pub profile: String,
    pub key: String,
    pub id: Option<String>,
    pub backend: Option<String>,
    pub cursor: u64,
    pub status: Status,
    #[serde(default)]
    pub asks: Vec<String>,
    pub reason: Option<String>,
    /// The owner stream the foreman holds while the session is live (S176-5): local run data, not
    /// in the WIT record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<String>,
}

impl Session {
    pub fn new(profile: &str, key: String) -> Session {
        Session {
            profile: profile.into(),
            key,
            id: None,
            backend: None,
            cursor: 0,
            status: Status::Starting,
            asks: Vec::new(),
            reason: None,
            stream: None,
        }
    }
}

/// The overlay of every start: none, the profile as Alice authorized it.
pub const OVERLAY: &str = "{}";
/// The backend an implementer runs on (TECHNICAL 2).
pub const BACKEND: &str = "claude";
/// The backend a reviewer runs on: the other vendor (TECHNICAL 2).
pub const REVIEW_BACKEND: &str = "openai";
/// The longest serialized input of one call (harness 9.3: `too-large(262144)`).
pub const INPUT_LIMIT: usize = 262_144;
/// Bounds on the kernel's answers (TECHNICAL 4): a session id (harness 9.3), a backend or profile
/// name, the open asks of a session (harness 9.3) and an ask id; a reason is cut at `REASON`.
pub const ID_LIMIT: usize = 64;
pub const NAME_LIMIT: usize = 64;
pub const ASKS_LIMIT: usize = 64;
pub const ASK_LIMIT: usize = 256;
pub const REASON: usize = 1000;

/// The profiles the kernel lets this mod use on the Claude backend, in the kernel's order.
pub fn claude_profiles(kernel: &impl Kernel) -> Vec<ProfileInfo> {
    profiles_on(kernel, BACKEND)
}

/// The profiles the kernel lets this mod use on the OpenAI backend, in the kernel's order.
pub fn openai_profiles(kernel: &impl Kernel) -> Vec<ProfileInfo> {
    profiles_on(kernel, REVIEW_BACKEND)
}

fn profiles_on(kernel: &impl Kernel, backend: &str) -> Vec<ProfileInfo> {
    kernel
        .profiles()
        .into_iter()
        .filter(|p| p.backend == backend)
        .collect()
}

/// The first input: one ACP text block with the build brief (TECHNICAL 1.2). It starts with a
/// letter, never with `/` (a slash command, which the kernel refuses).
pub fn brief(s: &Snapshot, checkout: &str) -> String {
    let mut text = format!(
        "You are the implementer of slice {} of {}.\n\
         Work in the folder {checkout}: a checkout of base {} on branch {}.\n\
         Do not push, merge or publish; Alice reviews and applies your diff.\n\n\
         Scope:\n{}\n\nAcceptance criteria:\n",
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
    json!([{"type": "text", "text": text}]).to_string()
}

/// The reviewer's first input: one ACP text block with the frozen brief, the PR observation, the
/// diff and the checks of one evidence revision, and the request for a verdict and findings
/// (TECHNICAL 2). It holds no checkout path, and starts with a letter.
pub fn review_input(s: &Snapshot, e: &Evidence) -> String {
    let o = &e.observation;
    let mut text = format!(
        "You are the independent reviewer of slice {} of {}, on another vendor than its \
         implementer. You have no checkout and no tools: review only the evidence below, which \
         Alice recorded by hand. Do not ask to run anything.\n\n\
         Base {}, branch {}.\n\nScope:\n{}\n\nAcceptance criteria:\n",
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
    text.push_str(&format!(
        "\nEvidence revision {}: PR #{} of {} into {}, from branch {} of {}, at head {} \
         (observed {}).\n\nRequired checks at that head:\n",
        e.revision, o.number, o.repository, o.target, o.source, o.source_repository, o.head,
        o.observed_at
    ));
    if e.checks.is_empty() {
        text.push_str("Alice confirmed that the project requires no checks.\n");
    }
    for c in &e.checks {
        let outcome = match c.outcome {
            Some(Outcome::Pass) => "pass",
            Some(Outcome::Fail) => "fail",
            None => "pending",
        };
        text.push_str(&format!(
            "- {}: {outcome} ({}): {}\n",
            c.name, c.reference, c.summary
        ));
    }
    text.push_str(&format!(
        "\nThe diff at head {}:\n\n{}\n\n\
         Answer with your verdict, approve or request changes, then each finding on its own \
         line: its location (a file and line, or the whole slice) and its reason. A request for \
         changes names at least one finding.\n",
        o.head, e.diff
    ));
    blocks(&text)
}

/// An excerpt Alice adds to a review, as the input of `say`: it names its head and revision.
pub fn excerpt_input(head: &str, revision: u32, text: &str) -> String {
    blocks(&format!(
        "Alice adds an excerpt of head {head} (evidence revision {revision}) to your review:\n\n{text}"
    ))
}

fn blocks(text: &str) -> String {
    json!([{"type": "text", "text": text}]).to_string()
}

/// The kernel's words for an error.
/// Whether the session's transcript, read by index up to `cursor`, holds a reply: at least one
/// message entry of the `agent` role (the kernel's reviewer) with non-empty text (review S186 r2,
/// r3). At most 64 pages of 256 entries are read; past them there is no reply to confirm.
pub fn has_reply(kernel: &impl Kernel, session: &str, cursor: u64) -> Result<bool, KernelError> {
    let mut after = 0;
    for _ in 0..64 {
        if after >= cursor {
            break;
        }
        let page = kernel.read(session, after, 256)?;
        if page.entries.is_empty() {
            break;
        }
        if page.entries.iter().any(|e| reply_text(e)) {
            return Ok(true);
        }
        let next = page
            .entries
            .last()
            .and_then(|e| serde_json::from_str::<Value>(e).ok()?.get("i")?.as_u64())
            .unwrap_or(after + page.entries.len() as u64);
        after = next.max(after + 1);
    }
    Ok(false)
}

/// A message entry whose `body.role` is exactly `agent`, the kernel's reviewer role (an allow-list:
/// `tool`, `system`, `user` and any other role are no reply, review S186 r3), with some non-empty
/// text content (the kernel's entry, as the page reads it: `body.role` and `body.content[]` of
/// `{"type":"text","text":...}`).
pub fn reply_text(entry: &str) -> bool {
    let Ok(e) = serde_json::from_str::<Value>(entry) else {
        return false;
    };
    if e.get("kind").and_then(Value::as_str) != Some("message") {
        return false;
    }
    let Some(body) = e.get("body") else {
        return false;
    };
    match body.get("role").and_then(Value::as_str) {
        Some("agent") => {}
        _ => return false,
    }
    body.get("content").and_then(Value::as_array).is_some_and(|c| {
        c.iter().any(|part| {
            part.get("type").and_then(Value::as_str) == Some("text")
                && part.get("text").and_then(Value::as_str).is_some_and(|t| !t.trim().is_empty())
        })
    })
}

pub fn words(e: &KernelError) -> String {
    match e {
        KernelError::UnknownSession => "unknown-session".into(),
        KernelError::Other(w) => cut(w),
    }
}

/// `s` cut to at most `REASON` bytes, the ellipsis included, on a character boundary.
pub fn cut(s: &str) -> String {
    if s.len() <= REASON {
        return s.into();
    }
    let mut end = REASON - "…".len();
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &s[..end])
}

/// Sets the status and its reason (cut); the open asks stay only while waiting.
pub fn set(s: &mut Session, status: Status, reason: Option<String>) {
    s.status = status;
    s.reason = reason.map(|r| cut(&r));
    if status != Status::Waiting {
        s.asks.clear();
    }
}

fn unreadable(s: &mut Session, what: &str) {
    set(
        s,
        Status::Failed,
        Some(format!("The kernel's {what} is unreadable.")),
    );
}

/// An unreadable answer about a known session does not show that it stopped: its status stays
/// live, so the attempt stays unreconciled until a sync reads it stopped or gone (review S176 r1).
fn unclear(s: &mut Session, what: &str) {
    s.reason = Some(cut(&format!(
        "The kernel's {what} of session {} is unreadable: it is kept {} until a sync reads that it \
         stopped or is gone (stop it to end it).",
        s.id.as_deref().unwrap_or_default(),
        s.status.word()
    )));
}

/// Sends a pending start with its stored key, refreshes a live session from the kernel (its
/// backend, its turn and the transcript cursor), and holds the session's owner stream while it is
/// live: attached when none is held or the held one ended (`ended`), released once the session is
/// not live. A session that is not live stays as it is.
pub fn sync(kernel: &mut impl Kernel, s: &mut Session, brief: &str, folder: &str, ended: bool) {
    refresh(kernel, s, &Launch::InFolder { input: brief, folder });
    hold_stream(kernel, s, ended);
}

/// Sends a review's pending start (`start`, no folder) with its stored key and input, then
/// refreshes it as `sync` does, expecting the OpenAI backend and no workspace. A reviewer holds no
/// owner stream, so the kernel denies any tool ask it makes (harness 9.4, `by: kernel`).
/// It returns whether the kernel's current record held at this sync: `Some(true)` when it holds,
/// `Some(false)` when it failed the session (another profile, backend or a workspace), `None` when
/// it was not checked (the session is not live, or the kernel's list did not answer).
pub fn sync_review(kernel: &mut impl Kernel, s: &mut Session, input: &str) -> Option<bool> {
    refresh(kernel, s, &Launch::Review { input })
}

/// Checks the kernel's current record of a review session that is no longer live, as `holds`
/// does (review S208 r2 F2.2): true when it holds; a changed record fails the session; a session
/// the kernel no longer lists, or a list that did not answer, is false and keeps the session as it
/// is.
pub fn record_holds(kernel: &impl Kernel, s: &mut Session) -> bool {
    let Some(id) = s.id.clone() else { return false };
    match kernel.find(&id) {
        Ok(Some(info)) => holds(s, &id, &info, REVIEW_BACKEND, true),
        _ => false,
    }
}

/// Sends one excerpt with `say` under its key: on success the session is running again; an error
/// is kept as the reason, and the excerpt stays unsent.
pub fn say(kernel: &mut impl Kernel, s: &mut Session, key: &str, input: &str) -> bool {
    let Some(id) = s.id.clone() else { return false };
    match kernel.say(&id, key, input) {
        Ok(_) => {
            set(s, Status::Running, None);
            true
        }
        Err(e) => {
            s.reason = Some(cut(&format!(
                "The kernel refused an excerpt: {}. The next sync sends it again.",
                words(&e)
            )));
            false
        }
    }
}

/// How a session is started, and what its kernel record must show.
enum Launch<'a> {
    /// The implementer: `start-in-folder`, on Claude.
    InFolder { input: &'a str, folder: &'a str },
    /// The reviewer: `start`, on OpenAI, with no workspace.
    Review { input: &'a str },
}

/// The owner stream of a live session (harness 9.4, 9.6): without one the kernel denies every tool
/// ask `no-owner`, so Alice would never see it.
pub fn hold_stream(kernel: &mut impl Kernel, s: &mut Session, ended: bool) {
    if !s.status.live() {
        if let Some(stream) = s.stream.take() {
            if !ended {
                kernel.release(&stream);
            }
        }
        return;
    }
    let Some(id) = s.id.clone() else { return };
    if s.stream.is_some() && !ended {
        return;
    }
    s.stream = None;
    match kernel.attach(&id, s.cursor) {
        Ok(stream) if !stream.is_empty() && stream.len() <= ID_LIMIT => s.stream = Some(stream),
        Ok(_) => {
            if s.reason.is_none() {
                s.reason = Some("The kernel's stream id is unreadable: tool asks are denied until the next sync attaches.".into());
            }
        }
        Err(e) => {
            if s.reason.is_none() {
                s.reason = Some(cut(&format!(
                    "The kernel refused the session's stream ({}): tool asks are denied until the next sync attaches.",
                    words(&e)
                )));
            }
        }
    }
}

fn refresh(kernel: &mut impl Kernel, s: &mut Session, launch: &Launch) -> Option<bool> {
    let expected = match launch {
        Launch::InFolder { .. } => BACKEND,
        Launch::Review { .. } => REVIEW_BACKEND,
    };
    if s.status == Status::Starting && s.id.is_none() {
        let started = match launch {
            Launch::InFolder { input, folder } => {
                kernel.start_in_folder(&s.key, &s.profile, OVERLAY, input, folder)
            }
            Launch::Review { input } => kernel.start(&s.key, &s.profile, OVERLAY, input),
        };
        match started {
            Ok(id) if !id.is_empty() && id.len() <= ID_LIMIT => {
                s.id = Some(id);
                s.status = Status::Running;
            }
            Ok(_) => {
                unreadable(s, "session id");
                return None;
            }
            Err(e) => {
                set(
                    s,
                    Status::Failed,
                    Some(format!("The kernel refused the start: {}.", words(&e))),
                );
                return None;
            }
        }
    }
    if !s.status.live() {
        return None;
    }
    let id = s.id.clone()?;
    let gone = |s: &mut Session| {
        let cursor = s.cursor;
        set(
            s,
            Status::Lost,
            Some(format!(
                "The kernel no longer knows session {id} (last transcript index {cursor})."
            )),
        )
    };
    let held = match kernel.find(&id) {
        Ok(None) | Err(KernelError::UnknownSession) => {
            gone(s);
            return None;
        }
        Err(e) => {
            s.reason = Some(cut(&format!("The kernel's list failed: {}.", words(&e))));
            None
        }
        Ok(Some(info)) => {
            if !holds(s, &id, &info, expected, matches!(launch, Launch::Review { .. })) {
                return Some(false);
            }
            match turn(&info.turn) {
                Some((status, asks, reason)) => {
                    set(s, status, reason);
                    s.asks = asks;
                }
                None => {
                    unclear(s, "turn state");
                    return Some(true);
                }
            }
            Some(true)
        }
    };
    match kernel.read(&id, s.cursor, 1) {
        Ok(page) if page.last > s.cursor => s.cursor = page.last,
        Err(KernelError::UnknownSession) => gone(s),
        _ => {}
    }
    held
}

/// Checks the kernel's record of a known session: a bounded backend, the expected one, the profile
/// Alice selected (review S208 r1 F1.1), and for a reviewer no workspace. Otherwise the session is unclear (an unreadable backend) or failed, and
/// this is false.
fn holds(s: &mut Session, id: &str, info: &SessionInfo, expected: &str, review: bool) -> bool {
    if info.backend.is_empty() || info.backend.len() > NAME_LIMIT {
        unclear(s, "backend");
        return false;
    }
    s.backend = Some(info.backend.clone());
    let wrong = if info.backend != expected {
        format!("Session {id} runs on backend {}, not {expected}.", info.backend)
    } else if info.profile != s.profile {
        format!("Session {id} runs on profile {}, not {}.", info.profile, s.profile)
    } else if review && info.workspace.is_some() {
        format!("Session {id} has a workspace; a reviewer has no checkout.")
    } else {
        return true;
    };
    set(s, Status::Failed, Some(wrong));
    false
}

/// Revalidates a review session against the kernel right before an excerpt is sent (review S186
/// r1): it must still be known, on the OpenAI backend and without a workspace. A changed session
/// fails, a gone one is lost, and an unanswered list keeps its reason; the excerpts stay unsent.
pub fn holds_review(kernel: &impl Kernel, s: &mut Session) -> bool {
    let Some(id) = s.id.clone() else { return false };
    match kernel.find(&id) {
        Ok(Some(info)) => holds(s, &id, &info, REVIEW_BACKEND, true),
        Ok(None) | Err(KernelError::UnknownSession) => {
            let cursor = s.cursor;
            set(
                s,
                Status::Lost,
                Some(format!(
                    "The kernel no longer knows session {id} (last transcript index {cursor})."
                )),
            );
            false
        }
        Err(e) => {
            s.reason = Some(cut(&format!(
                "The kernel's list failed: {}. The excerpts wait for the next sync.",
                words(&e)
            )));
            false
        }
    }
}

type Turn = (Status, Vec<String>, Option<String>);

/// The kernel's turn JSON (harness 9.3) as a status, the open asks and a reason; `None` when it is
/// unreadable.
pub fn turn(text: &str) -> Option<Turn> {
    let v: Value = serde_json::from_str(text).ok()?;
    let text_of = |v: &Value| match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    Some(match v.get("state")?.as_str()? {
        "running" => {
            let consent = v
                .get("activity")
                .filter(|a| a.get("kind").and_then(Value::as_str) == Some("consent"));
            let reason = consent.map(|a| {
                format!(
                    "The host asks for your consent ({}): answer it in the app.",
                    a.get("what").map(text_of).unwrap_or_default()
                )
            });
            (Status::Running, Vec::new(), reason)
        }
        "paused" => (
            Status::Running,
            Vec::new(),
            Some("The session is paused at a usage limit; it resumes on its own.".into()),
        ),
        "waiting" => {
            let asks = v.get("asks")?.as_array()?;
            if asks.len() > ASKS_LIMIT {
                return None;
            }
            let asks = asks
                .iter()
                .map(|a| {
                    a.as_str()
                        .filter(|a| !a.is_empty() && a.len() <= ASK_LIMIT)
                        .map(String::from)
                })
                .collect::<Option<Vec<_>>>()?;
            (Status::Waiting, asks, None)
        }
        "idle" => {
            let stop = v.get("stop")?;
            match stop.get("kind")?.as_str()? {
                "completed" => (Status::Usable, Vec::new(), None),
                "interrupted" => (
                    Status::Stopped,
                    Vec::new(),
                    Some("The turn was interrupted.".into()),
                ),
                "stopped" => (
                    Status::Stopped,
                    Vec::new(),
                    Some(format!(
                        "The turn stopped at its {} limit.",
                        stop.get("limit").map(text_of).unwrap_or_default()
                    )),
                ),
                "failed" => {
                    let error = stop.get("error").map(text_of).unwrap_or_default();
                    // A refused consent ends the provider stream: `error` is then
                    // `provider-ended` and the refusal is in `cause` (harness 9.3).
                    let cause = stop.get("cause").map(text_of);
                    let refused = [Some(&error), cause.as_ref()]
                        .into_iter()
                        .flatten()
                        .find(|t| t.contains("consent-refused"));
                    let reason = match (refused, cause.as_ref()) {
                        (Some(what), _) => format!(
                            "The folder consent was denied ({what}): allow the checkout when \
                             the host asks, then start a new attempt."
                        ),
                        (None, Some(cause)) => format!("The turn failed: {error} ({cause})."),
                        (None, None) => format!("The turn failed: {error}."),
                    };
                    (Status::Failed, Vec::new(), Some(reason))
                }
                _ => return None,
            }
        }
        "unknown" => (
            Status::Lost,
            Vec::new(),
            Some("watane restarted during the turn: the session's state is unknown.".into()),
        ),
        "resume-lost" => (
            Status::Lost,
            Vec::new(),
            Some("Claude could not resume the session.".into()),
        ),
        _ => return None,
    })
}

/// A completed turn, for unit tests.
#[cfg(test)]
pub const DONE: &str = r#"{"state":"idle","stop":{"kind":"completed"},"seconds":3}"#;

/// A fake kernel for unit tests: it records the starts, answers, interrupts and cancels it gets.
#[cfg(test)]
#[derive(Default)]
pub struct Fake {
    pub profiles: Vec<ProfileInfo>,
    pub refusals: Vec<Refusal>,
    pub start: Option<Result<String, KernelError>>,
    pub sessions: Vec<SessionInfo>,
    pub last: u64,
    pub starts: Vec<(String, String, String, String)>,
    /// The review starts: key, profile, overlay, input.
    pub plain: Vec<(String, String, String, String)>,
    pub review_start: Option<Result<String, KernelError>>,
    pub says: Vec<(String, String, String)>,
    pub say: Option<KernelError>,
    pub answers: Vec<(String, String, String, String)>,
    pub interrupts: Vec<String>,
    pub cancels: Vec<String>,
    pub answer: Option<KernelError>,
    pub attaches: Vec<(String, u64)>,
    pub releases: Vec<String>,
    pub attach: Option<KernelError>,
    /// The text of the reviewer's message at the last index; without it no entry has a body.
    pub reply: Option<String>,
    /// Sessions with a transcript of their own: these entries (each with its `i`) in place of the
    /// generic ones, read after `after`, at most `max`.
    pub transcripts: Vec<(String, Vec<String>)>,
}

#[cfg(test)]
impl Fake {
    /// One Claude profile `impl`, a start that gives `s1`, and `s1` with this turn.
    pub fn claude(turn: &str) -> Fake {
        Fake {
            profiles: vec![ProfileInfo {
                name: "impl".into(),
                backend: "claude".into(),
                model: None,
            }],
            start: Some(Ok("s1".into())),
            sessions: vec![SessionInfo {
                id: "s1".into(),
                profile: "impl".into(),
                backend: "claude".into(),
                workspace: Some("/c".into()),
                turn: turn.into(),
            }],
            last: 7,
            ..Fake::default()
        }
    }

    pub fn turn(&mut self, turn: &str) {
        self.sessions[0].turn = turn.into();
    }

    /// Adds an OpenAI profile `rev`, a review start that gives `r1`, and `r1` with this turn.
    pub fn with_reviewer(mut self, turn: &str) -> Fake {
        self.profiles.push(ProfileInfo {
            name: "rev".into(),
            backend: "openai".into(),
            model: Some("gpt".into()),
        });
        self.review_start = Some(Ok("r1".into()));
        self.sessions.push(SessionInfo {
            id: "r1".into(),
            profile: "rev".into(),
            backend: "openai".into(),
            workspace: None,
            turn: turn.into(),
        });
        self
    }

    /// The session with this id.
    pub fn session(&mut self, id: &str) -> &mut SessionInfo {
        self.sessions.iter_mut().find(|s| s.id == id).expect("a session of the fake")
    }
}

#[cfg(test)]
impl Kernel for Fake {
    fn profiles(&self) -> Vec<ProfileInfo> {
        self.profiles.clone()
    }
    fn check(&self, _: &str, _: &str) -> Vec<Refusal> {
        self.refusals.clone()
    }
    fn start_in_folder(
        &mut self,
        key: &str,
        profile: &str,
        overlay: &str,
        _input: &str,
        folder: &str,
    ) -> Result<String, KernelError> {
        self.starts
            .push((key.into(), profile.into(), overlay.into(), folder.into()));
        self.start.clone().expect("the fake was given no start")
    }
    fn start(
        &mut self,
        key: &str,
        profile: &str,
        overlay: &str,
        input: &str,
    ) -> Result<String, KernelError> {
        self.plain
            .push((key.into(), profile.into(), overlay.into(), input.into()));
        self.review_start
            .clone()
            .expect("the fake was given no review start")
    }
    fn say(&mut self, session: &str, key: &str, input: &str) -> Result<u64, KernelError> {
        if let Some(e) = &self.say {
            return Err(e.clone());
        }
        self.says.push((session.into(), key.into(), input.into()));
        Ok(self.says.len() as u64)
    }
    fn find(&self, session: &str) -> Result<Option<SessionInfo>, KernelError> {
        Ok(self.sessions.iter().find(|s| s.id == session).cloned())
    }
    fn read(&self, session: &str, after: u64, max: u32) -> Result<Page, KernelError> {
        if !self.sessions.iter().any(|s| s.id == session) {
            return Err(KernelError::UnknownSession);
        }
        if let Some((_, entries)) = self.transcripts.iter().find(|(id, _)| id == session) {
            let index = |e: &String| {
                serde_json::from_str::<Value>(e).ok().and_then(|v| v.get("i")?.as_u64())
            };
            return Ok(Page {
                entries: entries
                    .iter()
                    .filter(|e| index(e).is_some_and(|i| i > after))
                    .take(max as usize)
                    .cloned()
                    .collect(),
                last: entries.iter().filter_map(index).max().unwrap_or(0),
            });
        }
        Ok(Page {
            entries: (after + 1..=self.last)
                .map(|i| match &self.reply {
                    Some(text) if i == self.last => json!({"v": 1, "i": i, "kind": "message",
                        "body": {"role": "agent", "content": [{"type": "text", "text": text}]}})
                    .to_string(),
                    _ => format!(r#"{{"v":1,"i":{i},"kind":"message"}}"#),
                })
                .collect(),
            last: self.last,
        })
    }
    fn answer(
        &mut self,
        session: &str,
        key: &str,
        ask: &str,
        decision: &str,
    ) -> Result<(), KernelError> {
        if let Some(e) = &self.answer {
            return Err(e.clone());
        }
        self.answers
            .push((session.into(), key.into(), ask.into(), decision.into()));
        Ok(())
    }
    fn interrupt(&mut self, session: &str) -> Result<(), KernelError> {
        self.interrupts.push(session.into());
        self.turn(r#"{"state":"idle","stop":{"kind":"interrupted"}}"#);
        Ok(())
    }
    fn cancel(&mut self, session: &str) {
        self.cancels.push(session.into());
    }
    fn attach(&mut self, session: &str, after: u64) -> Result<String, KernelError> {
        self.attaches.push((session.into(), after));
        match &self.attach {
            Some(e) => Err(e.clone()),
            None => Ok(format!("st{}", self.attaches.len())),
        }
    }
    fn release(&mut self, stream: &str) {
        self.releases.push(stream.into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn started() -> Session {
        Session::new("impl", "run-1/attempt-1".into())
    }

    /// Review S186 r2 F2.1: only a message of the agent with non-empty text is a reply.
    #[test]
    fn r2_f2_1_a_reply_is_a_message_of_the_agent_with_text() {
        let msg = |role: &str, text: &str| {
            json!({"v": 1, "i": 1, "kind": "message",
                "body": {"role": role, "content": [{"type": "text", "text": text}]}})
            .to_string()
        };
        assert!(reply_text(&msg("agent", "Approve.")));
        assert!(!reply_text(&msg("user", "Review this.")), "the input is not a reply");
        assert!(!reply_text(&msg("agent", "  ")), "blank text");
        assert!(!reply_text(r#"{"v":1,"i":1,"kind":"message"}"#), "no author, no text");
        assert!(!reply_text(r#"{"v":1,"i":1,"kind":"tool","body":{"role":"agent"}}"#));
        assert!(!reply_text("not json"));
    }

    /// Review S186 r3 F3.1: only the kernel's reviewer role, `agent`, makes a reply.
    #[test]
    fn r3_f3_1_only_a_message_of_the_agent_role_is_a_reply() {
        let msg = |role: &str| {
            json!({"v": 1, "i": 1, "kind": "message",
                "body": {"role": role, "content": [{"type": "text", "text": "Approve."}]}})
            .to_string()
        };
        assert!(reply_text(&msg("agent")));
        for role in ["tool", "system", "user"] {
            assert!(!reply_text(&msg(role)), "role {role} is not the reviewer");
        }
    }

    #[test]
    fn s176_1_ac1_only_claude_profiles_in_the_kernels_order() {
        let mut k = Fake::claude(DONE);
        k.profiles.insert(
            0,
            ProfileInfo {
                name: "rev".into(),
                backend: "openai".into(),
                model: Some("m".into()),
            },
        );
        k.profiles.push(ProfileInfo {
            name: "b".into(),
            backend: "claude".into(),
            model: Some("opus".into()),
        });
        let names: Vec<_> = claude_profiles(&k).into_iter().map(|p| p.name).collect();
        assert_eq!(names, ["impl", "b"]);
        assert!(claude_profiles(&Fake::default()).is_empty());
    }

    #[test]
    fn s176_1_ac3_a_pending_start_is_sent_with_its_key_then_refreshed() {
        let mut k = Fake::claude(DONE);
        let mut s = started();
        sync(&mut k, &mut s, "[]", "/c", false);
        assert_eq!(
            k.starts,
            [("run-1/attempt-1".into(), "impl".into(), "{}".into(), "/c".into())]
        );
        assert_eq!(
            (s.id.as_deref(), s.backend.as_deref(), s.status, s.cursor),
            (Some("s1"), Some("claude"), Status::Usable, 7)
        );
        let before = s.clone();
        k.turn(r#"{"state":"running","since":1}"#);
        sync(&mut k, &mut s, "[]", "/c", false);
        assert_eq!((s, k.starts.len()), (before, 1), "usable is not refreshed again");
    }

    #[test]
    fn s176_1_ac3_a_refused_start_fails_with_the_kernels_words() {
        let mut k = Fake::claude(DONE);
        k.start = Some(Err(KernelError::Other("busy".into())));
        let mut s = started();
        sync(&mut k, &mut s, "[]", "/c", false);
        assert_eq!(s.status, Status::Failed);
        assert_eq!(s.reason.as_deref(), Some("The kernel refused the start: busy."));
        assert_eq!(s.id, None);
    }

    #[test]
    fn s176_1_ac3_the_turn_maps_to_a_status() {
        let cases = [
            (r#"{"state":"running","since":1}"#, Status::Running),
            (r#"{"state":"paused","until":5}"#, Status::Running),
            (r#"{"state":"waiting","asks":["a1","a2"]}"#, Status::Waiting),
            (DONE, Status::Usable),
            (r#"{"state":"idle","stop":{"kind":"interrupted"}}"#, Status::Stopped),
            (r#"{"state":"idle","stop":{"kind":"stopped","limit":"max-turns"}}"#, Status::Stopped),
            (r#"{"state":"idle","stop":{"kind":"failed","error":"provider-ended"}}"#, Status::Failed),
            (r#"{"state":"unknown"}"#, Status::Lost),
            (r#"{"state":"resume-lost"}"#, Status::Lost),
        ];
        for (text, status) in cases {
            assert_eq!(turn(text).map(|t| t.0), Some(status), "{text}");
        }
        assert_eq!(
            turn(r#"{"state":"waiting","asks":["a1","a2"]}"#).unwrap().1,
            ["a1", "a2"]
        );
        for bad in ["", "{", "[]", r#"{"state":"sleeping"}"#, r#"{"state":"idle","stop":{}}"#] {
            assert_eq!(turn(bad), None, "{bad}");
        }
    }

    #[test]
    fn s176_1_ac3_a_denied_folder_consent_is_named() {
        let t = turn(
            r#"{"state":"idle","stop":{"kind":"failed","error":"consent-refused(workspace:/c)"}}"#,
        )
        .unwrap();
        assert_eq!(t.0, Status::Failed);
        assert!(t.2.unwrap().starts_with("The folder consent was denied"));
        let pending =
            turn(r#"{"state":"running","since":1,"activity":{"kind":"consent","what":"folder /c"}}"#)
                .unwrap();
        assert!(pending.2.unwrap().contains("folder /c"));
    }

    /// S176-5 on the real host: without a live owner stream the kernel denies every Claude ask
    /// `no-owner` (harness 9.6), so a live session holds one, attached once, again after it
    /// ended, and released when the session is no longer live.
    #[test]
    fn s176_5_a_live_session_holds_its_owner_stream() {
        let running = r#"{"state":"running","since":1}"#;
        let mut k = Fake::claude(running);
        let mut s = started();
        sync(&mut k, &mut s, "[]", "/c", false);
        assert_eq!(s.status, Status::Running);
        assert_eq!(k.attaches, vec![("s1".to_string(), 7)]);
        assert_eq!(s.stream.as_deref(), Some("st1"));
        sync(&mut k, &mut s, "[]", "/c", false);
        assert_eq!(k.attaches.len(), 1, "a held stream is not attached again");
        sync(&mut k, &mut s, "[]", "/c", true);
        assert_eq!(k.attaches.len(), 2, "an ended stream is attached again");
        assert_eq!(s.stream.as_deref(), Some("st2"));
        assert!(k.releases.is_empty());
        k.turn(DONE);
        sync(&mut k, &mut s, "[]", "/c", false);
        assert_eq!(s.status, Status::Usable);
        assert_eq!(k.releases, vec!["st2".to_string()]);
        assert_eq!(s.stream, None);
        sync(&mut k, &mut s, "[]", "/c", false);
        assert_eq!(k.attaches.len(), 2, "a session that is not live attaches nothing");
    }

    #[test]
    fn s176_5_a_refused_stream_is_named_and_tried_again() {
        let mut k = Fake::claude(r#"{"state":"running","since":1}"#);
        k.attach = Some(KernelError::Other("not-owner".into()));
        let mut s = started();
        sync(&mut k, &mut s, "[]", "/c", false);
        assert_eq!(s.status, Status::Running);
        assert_eq!(s.stream, None);
        assert!(s.reason.as_deref().unwrap().contains("not-owner"), "{:?}", s.reason);
        k.attach = None;
        sync(&mut k, &mut s, "[]", "/c", false);
        assert_eq!(s.stream.as_deref(), Some("st2"));
        assert_eq!(s.reason, None);
    }

    /// S176-5 on the real host (kernel 950f2dac, watane 094804b8): a refused workspace consent
    /// ends the provider stream, so the turn is `failed {error: provider-ended, cause}` and the
    /// consent is in `cause` (harness 9.3, record.rs `Stop::Failed`).
    #[test]
    fn s176_5_a_denied_folder_consent_in_the_stream_cause_is_named() {
        let real = r#"{"state":"idle","stop":{"kind":"failed","error":"provider-ended","cause":"consent-refused(workspace:local/claude-code:/c)"}}"#;
        let t = turn(real).unwrap();
        assert_eq!(t.0, Status::Failed);
        let reason = t.2.unwrap();
        assert!(reason.starts_with("The folder consent was denied"), "{reason}");
        assert!(reason.contains("workspace:local/claude-code:/c"), "{reason}");
        let other = r#"{"state":"idle","stop":{"kind":"failed","error":"provider-ended","cause":"exit(3)"}}"#;
        assert_eq!(
            turn(other).unwrap().2.unwrap(),
            "The turn failed: provider-ended (exit(3))."
        );
    }

    #[test]
    fn s176_1_ac3_a_session_gone_from_the_list_is_lost_and_another_backend_fails() {
        let mut k = Fake::claude(DONE);
        let mut s = started();
        s.id = Some("s9".into());
        s.status = Status::Running;
        s.cursor = 3;
        sync(&mut k, &mut s, "[]", "/c", false);
        assert_eq!(s.status, Status::Lost);
        assert_eq!(
            s.reason.as_deref(),
            Some("The kernel no longer knows session s9 (last transcript index 3).")
        );
        let mut s = started();
        k.sessions[0].backend = "openai".into();
        sync(&mut k, &mut s, "[]", "/c", false);
        assert_eq!(s.status, Status::Failed);
        assert_eq!(s.backend.as_deref(), Some("openai"));
    }

    #[test]
    fn s176_1_ac4_the_brief_names_the_snapshot_and_checkout() {
        let s: Snapshot = crate::snapshot::parse(&format!(
            r#"{{"version":1,"project":"https://github.com/a/b","slice":"S1","plan_revision":"{a}",
            "base":"{a}","branch":"s","scope":"the scope","acceptance":["one","two"],
            "decisions":[{{"status":"settled","text":"d"}}]}}"#,
            a = "a".repeat(40)
        ))
        .unwrap();
        let input: Value = serde_json::from_str(&brief(&s, "/Users/alice/b")).unwrap();
        assert_eq!(input[0]["type"], "text");
        let text = input[0]["text"].as_str().unwrap();
        assert!(!text.trim_start().starts_with('/'));
        for part in [
            "slice S1",
            "https://github.com/a/b",
            "/Users/alice/b",
            &"a".repeat(40),
            "branch s",
            "the scope",
            "1. one",
            "2. two",
            "1. d",
        ] {
            assert!(text.contains(part), "{part}");
        }
    }

    #[test]
    fn s176_1_ac11_unreadable_kernel_answers_fail_and_reasons_are_cut() {
        let mut k = Fake::claude(DONE);
        k.start = Some(Ok("s".repeat(65)));
        let mut s = started();
        sync(&mut k, &mut s, "[]", "/c", false);
        assert_eq!((s.status, s.id.clone()), (Status::Failed, None));
        let many: Vec<String> = (0..65).map(|i| format!("a{i}")).collect();
        let text = json!({"state":"waiting","asks":many}).to_string();
        assert_eq!(turn(&text), None);
        let long = json!({"state":"waiting","asks":["a".repeat(257)]}).to_string();
        assert_eq!(turn(&long), None);
        let mut k = Fake::claude(DONE);
        k.sessions[0].backend = "b".repeat(65);
        let mut s = started();
        sync(&mut k, &mut s, "[]", "/c", false);
        // Review S176 r1, F1.1: the session is known, so it stays live and is not replaced.
        assert_eq!((s.status, s.backend.clone()), (Status::Running, None));
        assert!(s.reason.as_deref().unwrap().contains("backend of session s1 is unreadable"));
        let huge = json!({"state":"idle","stop":{"kind":"failed","error":"é".repeat(2000)}});
        let mut k = Fake::claude(&huge.to_string());
        let mut s = started();
        sync(&mut k, &mut s, "[]", "/c", false);
        let reason = s.reason.unwrap();
        assert!(reason.len() <= REASON, "{}", reason.len());
    }

    /// Review S176 r2: a stored reason stays within the 1,000-byte bound of TECHNICAL 4.
    #[test]
    fn adv_s176_cut_reason_within_bound() {
        assert!(cut(&"a".repeat(REASON + 1)).len() <= REASON);
        assert!(cut(&"é".repeat(REASON)).len() <= REASON);
        assert_eq!(cut(&"a".repeat(REASON)), "a".repeat(REASON));
    }
}
