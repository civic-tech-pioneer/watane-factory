//! The Foreman page's logic: preview and import of a pasted snapshot as a run, and the run's way
//! through building, checking, review and merge (TECHNICAL 1.1, 1.2), with the implementer's
//! and review sessions through the agent kernel (TECHNICAL 2). State keys: `run/count`, `run/<n>`,
//! `run/<n>/evidence/<revision>`, `run/<n>/review/<attempt>`, `run/<n>/review-input/<attempt>`.

use crate::checked::{self, Judge};
use crate::delegation::{self, Delegation};
use crate::evidence::{self, Evidence, Receipt, Review, Status, Verdict};
use crate::session::{self, Kernel, Page, Session};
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

/// An implementer or review attempt, each with its kernel session (JF1-2b, JF1-3b). A review
/// attempt names the evidence revision it was started on and holds Alice's excerpts; its frozen
/// input and its confirmed review are keys of their own. A record of S173 or S174 has no
/// `session`; an S174 review attempt is a stand-in (backend `stand-in`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attempt {
    pub number: u32,
    pub role: String,
    pub backend: String,
    #[serde(default)]
    pub evidence: Option<u32>,
    #[serde(default)]
    pub session: Option<Session>,
    #[serde(default)]
    pub excerpts: Vec<Excerpt>,
    /// A checked implementer attempt (S216): Alice's judge checks its brief and tool calls.
    #[serde(default)]
    pub checked: bool,
    /// What the judge said, read from the transcript of a checked attempt.
    #[serde(default)]
    pub judge: Judge,
}

/// A same-head excerpt Alice adds to a review, sent with `say` by the next sync.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Excerpt {
    pub head: String,
    pub text: String,
    pub sent: bool,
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
    /// The delegated rounds (S208), in number order.
    #[serde(default)]
    pub delegations: Vec<Delegation>,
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
        delegations: Vec::new(),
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

/// The Claude profiles the kernel authorizes for this mod.
pub fn implementer_profiles(kernel: &impl Kernel) -> Vec<session::ProfileInfo> {
    session::claude_profiles(kernel)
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

/// Records an implementer attempt under the profile Alice picked, with the request key of its start,
/// and puts the run at building. It sends nothing: `sync_implementer` sends the start with that key,
/// so a start whose answer was lost is sent again with the same key and the kernel answers with
/// the session it kept.
pub fn start_implementer(
    store: &mut impl Store,
    kernel: &impl Kernel,
    id: &str,
    step: u32,
    profile: &str,
) -> Result<Run, Problem> {
    start(store, kernel, id, step, profile, false)
}

/// As `start_implementer`, as a checked attempt (S216): under a Claude profile while the host's
/// Claude provider is the checked one (harness 10), so Alice's judge checks its brief and each tool
/// call. Its brief waits for the judge's verdict.
pub fn start_checked_implementer(
    store: &mut impl Store,
    kernel: &impl Kernel,
    id: &str,
    step: u32,
    profile: &str,
) -> Result<Run, Problem> {
    start(store, kernel, id, step, profile, true)
}

fn start(
    store: &mut impl Store,
    kernel: &impl Kernel,
    id: &str,
    step: u32,
    profile: &str,
    checked: bool,
) -> Result<Run, Problem> {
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
        reconciled(run, "start another attempt")?;
        if !checked && run.attempts.iter().any(|a| a.checked) {
            return Err(problem(
                "unchecked",
                "This run has a checked implementer attempt, and there is no unchecked fallback: \
                 start a checked attempt under a Claude profile the checked provider runs.",
            ));
        }
        let profiles = session::claude_profiles(kernel);
        if profiles.is_empty() {
            return Err(problem("no-profile", NO_PROFILE));
        }
        if profile.len() > session::NAME_LIMIT || !profiles.iter().any(|p| p.name == profile) {
            return Err(problem(
                "no-profile",
                format!(
                    "`{}` is not a Claude profile authorized for the factory mod; pick one of: {}.",
                    session::cut(profile),
                    profiles
                        .iter()
                        .map(|p| p.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
        }
        refused(kernel, profile)?;
        let number = run.attempts.len() as u32 + 1;
        run.attempts.push(Attempt {
            number,
            role: "implementer".into(),
            backend: session::BACKEND.into(),
            evidence: None,
            session: Some(Session::new(
                profile,
                format!("{}/attempt-{number}", run.id),
            )),
            excerpts: Vec::new(),
            checked,
            judge: if checked { Judge::new() } else { Judge::default() },
        });
        run.active_attempt = Some(number);
        run.state = State::Building;
        Ok(())
    })
}

/// The OpenAI profiles the kernel authorizes for this mod: the reviewer's.
pub fn reviewer_profiles(kernel: &impl Kernel) -> Vec<session::ProfileInfo> {
    session::openai_profiles(kernel)
}

/// No Claude profile is authorized: where Alice allows one.
pub const NO_PROFILE: &str = "No Claude profile is authorized for the factory mod: allow one for it \
     in the agent's profile manager, then pick it here.";

/// Sends the active attempt's pending start with its key, then records the session's id, actual
/// backend, status and transcript cursor from the kernel.
pub fn sync_implementer(
    store: &mut impl Store,
    kernel: &mut impl Kernel,
    id: &str,
    step: u32,
) -> Result<Run, Problem> {
    act(store, id, step, |store, _, run| {
        in_state(run, &[State::Building], "sync the implementer")?;
        let checkout = run.checkout.clone().unwrap_or_default();
        let brief = session::brief(&run.snapshot, &checkout);
        let a = active_attempt(run)?;
        let s = a.session.as_mut().expect("an active attempt has a session");
        let ended = stream_ended(store, s);
        session::sync(kernel, s, &brief, &checkout, ended);
        judge(kernel, a, ended);
        Ok(())
    })
}

/// Reads a checked attempt's checks and verdicts (checked::sync); a session it stopped releases
/// its owner stream.
fn judge(kernel: &mut impl Kernel, a: &mut Attempt, ended: bool) {
    if !a.checked {
        return;
    }
    let Some(s) = a.session.as_mut() else { return };
    let live = s.status.live();
    checked::sync(kernel, &mut a.judge, s);
    if live && !s.status.live() {
        session::hold_stream(kernel, s, ended);
    }
}

/// A page of an attempt's transcript from the kernel, after index `after`; stores nothing.
pub fn transcript(
    store: &impl Store,
    kernel: &impl Kernel,
    id: &str,
    attempt: u32,
    after: u64,
) -> Result<Page, Problem> {
    let (_, run) = find(store, id)?;
    let session = run
        .attempts
        .iter()
        .find(|a| a.number == attempt)
        .and_then(|a| a.session.as_ref()?.id.clone())
        .ok_or_else(|| no_session(&run))?;
    kernel
        .read(&session, after, 256)
        .map_err(|e| problem("kernel", session::words(&e)))
}

/// Alice's answer to an open tool ask of the active session, allow or deny; the kernel keeps the
/// answer under its own key. It changes no record.
pub fn answer_ask(
    store: &mut impl Store,
    kernel: &mut impl Kernel,
    id: &str,
    step: u32,
    attempt: u32,
    ask: &str,
    allow: bool,
) -> Result<Run, Problem> {
    act(store, id, step, |_, _, run| {
        in_state(run, &[State::Building], "answer a tool ask")?;
        if run.active_attempt != Some(attempt) {
            return Err(no_session(run));
        }
        let run_id = run.id.clone();
        let s = active_session(run)?;
        let Some(session_id) = s.id.clone() else {
            return Err(problem("no-session", "The attempt's start is not reconciled yet."));
        };
        if s.status != session::Status::Waiting || !s.asks.iter().any(|a| a == ask) {
            return Err(problem(
                "no-ask",
                format!(
                    "Attempt #{attempt} has no open tool ask {}.",
                    session::cut(ask)
                ),
            ));
        }
        let decision = if allow {
            r#"{"allow":true}"#
        } else {
            r#"{"deny":true}"#
        };
        kernel
            .answer(
                &session_id,
                &format!("{run_id}/attempt-{attempt}/ask/{ask}"),
                ask,
                decision,
            )
            .map_err(|e| problem("kernel", session::words(&e)))
    })
}

/// Interrupts the active session's turn, then records its state.
pub fn interrupt_implementer(
    store: &mut impl Store,
    kernel: &mut impl Kernel,
    id: &str,
    step: u32,
) -> Result<Run, Problem> {
    act(store, id, step, |store, _, run| {
        in_state(run, &[State::Building], "interrupt the implementer")?;
        let checkout = run.checkout.clone().unwrap_or_default();
        let brief = session::brief(&run.snapshot, &checkout);
        let s = working_session(run)?;
        let session_id = s.id.clone().expect("a working session has an id");
        kernel
            .interrupt(&session_id)
            .map_err(|e| problem("kernel", session::words(&e)))?;
        let ended = stream_ended(store, s);
        session::sync(kernel, s, &brief, &checkout, ended);
        judge(kernel, active_attempt(run)?, ended);
        Ok(())
    })
}

/// Stops the active session (the kernel's `cancel`): it is stopped, and its open asks closed.
pub fn stop_implementer(
    store: &mut impl Store,
    kernel: &mut impl Kernel,
    id: &str,
    step: u32,
) -> Result<Run, Problem> {
    act(store, id, step, |store, _, run| {
        in_state(run, &[State::Building], "stop the implementer")?;
        let s = working_session(run)?;
        kernel.cancel(s.id.as_deref().expect("a working session has an id"));
        s.status = session::Status::Stopped;
        s.reason = Some("Stopped by Alice.".into());
        s.asks.clear();
        let ended = stream_ended(store, s);
        session::hold_stream(kernel, s, ended);
        Ok(())
    })
}

/// The key that the mod's `stream-sink.ended` writes for an owner stream that ended.
pub fn ended_key(stream: &str) -> String {
    format!("stream-ended/{stream}")
}

/// Whether the owner stream the session holds has ended (the host said so to `stream-sink`).
fn stream_ended(store: &dyn Store, s: &Session) -> bool {
    s.stream
        .as_deref()
        .is_some_and(|st| store.get(&ended_key(st)).is_some())
}

fn no_session(run: &Run) -> Problem {
    problem(
        "no-session",
        format!("{} has no implementer session to act on.", run.id),
    )
}

/// The active attempt, with its session.
fn active_attempt(run: &mut Run) -> Result<&mut Attempt, Problem> {
    let refusal = no_session(run);
    let active = run.active_attempt;
    run.attempts
        .iter_mut()
        .find(|a| Some(a.number) == active && a.session.is_some())
        .ok_or(refusal)
}

/// The active attempt's session.
fn active_session(run: &mut Run) -> Result<&mut Session, Problem> {
    let refusal = no_session(run);
    let active = run.active_attempt;
    run.attempts
        .iter_mut()
        .find(|a| Some(a.number) == active)
        .and_then(|a| a.session.as_mut())
        .ok_or(refusal)
}

/// The active session, when it runs or waits: what interrupt and stop act on.
fn working_session(run: &mut Run) -> Result<&mut Session, Problem> {
    let refusal = no_session(run);
    let s = active_session(run)?;
    if s.id.is_some() && matches!(s.status, session::Status::Running | session::Status::Waiting) {
        Ok(s)
    } else {
        Err(refusal)
    }
}

/// Refused while the start of the active attempt or the active review is not reconciled, or its
/// session is live.
fn reconciled(run: &Run, what: &str) -> Result<(), Problem> {
    let live = run
        .attempts
        .iter()
        .filter(|a| Some(a.number) == run.active_attempt || Some(a.number) == run.active_review)
        .filter_map(|a| Some((a.number, a.session.as_ref()?)))
        .find(|(_, s)| s.status.live());
    match live {
        None => Ok(()),
        Some((n, s)) if s.status == session::Status::Starting => Err(problem(
            "unreconciled",
            format!(
                "The start of attempt #{n} (key {}) is not reconciled: sync it before you {what}.",
                s.key
            ),
        )),
        Some((n, s)) => Err(problem(
            "unreconciled",
            format!(
                "The session of attempt #{n} is {}: stop it before you {what}.",
                s.status.word()
            ),
        )),
    }
}

pub fn advance_to_checking(store: &mut impl Store, id: &str, step: u32) -> Result<Run, Problem> {
    act(store, id, step, |_, _, run| {
        in_state(run, &[State::Building], "advance to checking")?;
        let Some(active) = run.active_attempt else {
            return Err(problem(
                "no-attempt",
                "Start an implementer attempt before advancing to checking.",
            ));
        };
        let status = run.attempts[active as usize - 1]
            .session
            .as_ref()
            .map(|s| s.status);
        match status {
            Some(session::Status::Usable | session::Status::Stopped) => {}
            Some(status) => {
                return Err(problem(
                    "not-usable",
                    format!(
                        "Attempt #{active} is {}: advance once its session is usable or stopped.",
                        status.word()
                    ),
                ));
            }
            // An S173 or S174 attempt has no implementer session (review S176 r1, F1.2).
            None => {
                return Err(problem(
                    "not-usable",
                    format!(
                        "Attempt #{active} has no implementer session: start a new attempt, and \
                         advance once its session is usable or stopped."
                    ),
                ));
            }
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
    kernel: &mut impl Kernel,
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
        // The review of the older revision is superseded: its start must be reconciled first, and
        // a live session is stopped (TECHNICAL 1.2).
        let revision = new.revision;
        if let Some(s) = review_session(run) {
            if s.status == session::Status::Starting {
                return Err(problem(
                    "unreconciled",
                    format!(
                        "The start of the active review (key {}) is not reconciled: sync it before \
                         you record new evidence.",
                        s.key
                    ),
                ));
            }
            if s.status.live() {
                kernel.cancel(s.id.as_deref().expect("a live session past starting has an id"));
                s.status = session::Status::Stopped;
                s.reason = Some(format!("Superseded by evidence revision {revision}."));
                s.asks.clear();
            }
        }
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

/// Starts the independent review of the active, passing evidence revision under an OpenAI profile
/// Alice picked: it freezes the review input with a new attempt and its request key, makes it the
/// decision input and puts the run at reviewing; it sends nothing (`sync_review` sends the start).
/// At reviewing or ready it supersedes the older attempt, so readiness waits for its verdict.
pub fn start_review(
    store: &mut impl Store,
    kernel: &impl Kernel,
    id: &str,
    step: u32,
    profile: &str,
) -> Result<Run, Problem> {
    act(store, id, step, |store, n, run| {
        in_state(
            run,
            &[State::Checking, State::Reviewing, State::Ready],
            "start a review",
        )?;
        let evidence = passing(store, n, run)?;
        reconciled(run, "start a fresh review")?;
        let profiles = session::openai_profiles(kernel);
        if profiles.is_empty() {
            return Err(problem("no-profile", NO_REVIEWER));
        }
        if profile.len() > session::NAME_LIMIT || !profiles.iter().any(|p| p.name == profile) {
            return Err(problem(
                "no-profile",
                format!(
                    "`{}` is not an OpenAI profile authorized for the factory mod; pick one of: {}.",
                    session::cut(profile),
                    profiles
                        .iter()
                        .map(|p| p.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
        }
        if child_profiles(run).iter().any(|c| c == profile) {
            return Err(problem(
                "child",
                format!(
                    "`{profile}` is a delegated child profile of {}: the review is a separately \
                     selected top-level session; pick another OpenAI profile.",
                    run.id
                ),
            ));
        }
        refused(kernel, profile)?;
        let input = session::review_input(&run.snapshot, &evidence);
        if input.len() > session::INPUT_LIMIT {
            return Err(problem(
                "too-large",
                format!(
                    "The review input of evidence revision {} is {} bytes, over the kernel's \
                     limit of {} for one call. Nothing was cut or sent: record a smaller slice or \
                     evidence package you can stand behind.",
                    evidence.revision,
                    input.len(),
                    session::INPUT_LIMIT
                ),
            ));
        }
        let number = run.attempts.len() as u32 + 1;
        store.put(&format!("run/{n}/review-input/{number}"), input.as_bytes());
        run.attempts.push(Attempt {
            number,
            role: "reviewer".into(),
            backend: session::REVIEW_BACKEND.into(),
            evidence: Some(evidence.revision),
            session: Some(Session::new(
                profile,
                format!("{}/attempt-{number}", run.id),
            )),
            excerpts: Vec::new(),
            checked: false,
            judge: Judge::default(),
        });
        run.active_review = Some(number);
        run.state = State::Reviewing;
        Ok(())
    })
}

/// No OpenAI profile is authorized: where Alice allows one.
pub const NO_REVIEWER: &str = "No OpenAI profile is authorized for the factory mod: allow a \
     tool-free OpenAI profile with a model for it in the agent's profile manager, then pick it here.";

/// Refused when the kernel's `check` of the profile, without an overlay, gives refusals.
fn refused(kernel: &impl Kernel, profile: &str) -> Result<(), Problem> {
    let refusals = kernel.check(profile, session::OVERLAY);
    if refusals.is_empty() {
        return Ok(());
    }
    Err(problem(
        "refused",
        session::cut(&format!(
            "The kernel refuses profile {profile}: {}.",
            refusals
                .iter()
                .map(|r| format!("{}: {}", r.field, r.reason))
                .collect::<Vec<_>>()
                .join("; ")
        )),
    ))
}

/// Sends the active review's pending start (`start`, no folder, its stored key and frozen input)
/// and records the session's id, actual backend and status from the kernel; then, once the kernel
/// shows the session still on OpenAI without a workspace, sends its unsent excerpts (`say`, in
/// order) and refreshes it again. A failed `say` keeps the kernel's reason and the excerpt unsent.
pub fn sync_review(
    store: &mut impl Store,
    kernel: &mut impl Kernel,
    id: &str,
    step: u32,
) -> Result<Run, Problem> {
    act(store, id, step, |store, n, run| {
        in_state(run, &[State::Reviewing], "sync the reviewer")?;
        let refusal = no_review(run);
        let number = run.active_review.ok_or_else(|| refusal.clone())?;
        let input = store
            .get(&format!("run/{n}/review-input/{number}"))
            .and_then(|b| String::from_utf8(b).ok())
            .ok_or_else(|| refusal.clone())?;
        let run_id = run.id.clone();
        let children = child_sessions(run);
        let Attempt {
            session,
            excerpts,
            evidence,
            ..
        } = &mut run.attempts[number as usize - 1];
        let s = session.as_mut().ok_or(refusal)?;
        session::sync_review(kernel, s, &input);
        if let Some(id) = s.id.clone().filter(|id| children.contains(id)) {
            s.status = session::Status::Failed;
            s.reason = Some(format!(
                "Session {id} is a delegated child: the review is a top-level session."
            ));
            s.asks.clear();
            return Ok(());
        }
        let open = s.id.is_some() && (s.status.live() || s.status == session::Status::Usable);
        if open && excerpts.iter().any(|e| !e.sent) && session::holds_review(kernel, s) {
            for (k, e) in excerpts.iter_mut().enumerate().filter(|(_, e)| !e.sent) {
                let key = format!("{run_id}/attempt-{number}/excerpt-{}", k + 1);
                let text = session::excerpt_input(&e.head, evidence.unwrap_or_default(), &e.text);
                if !session::say(kernel, s, &key, &text) {
                    return Ok(());
                }
                e.sent = true;
            }
            session::sync_review(kernel, s, &input);
        }
        Ok(())
    })
}

/// The child profiles of the run's delegations: each one Alice named and each one a child runs.
fn child_profiles(run: &Run) -> Vec<String> {
    let mut names = Vec::new();
    for d in &run.delegations {
        names.push(d.child_profile.clone());
        names.extend(d.children.iter().filter_map(|c| c.profile.clone()));
    }
    names
}

/// The session ids of the run's delegated children.
fn child_sessions(run: &Run) -> Vec<String> {
    run.delegations
        .iter()
        .flat_map(|d| d.children.iter().map(|c| c.session.clone()))
        .collect()
}

/// The OpenAI profiles the kernel authorizes for this mod: a planning session's.
pub fn planning_profiles(kernel: &impl Kernel) -> Vec<session::ProfileInfo> {
    session::openai_profiles(kernel)
}

fn no_delegation(run: &Run) -> Problem {
    problem(
        "no-session",
        format!("{} has no planning session to act on.", run.id),
    )
}

/// Refused while the latest delegation's planning session is not reconciled or is live.
fn delegation_reconciled(run: &Run, what: &str) -> Result<(), Problem> {
    let Some(d) = run.delegations.last() else {
        return Ok(());
    };
    let s = &d.session;
    match s.status {
        session::Status::Starting => Err(problem(
            "unreconciled",
            format!(
                "The start of planning session #{} (key {}) is not reconciled: sync it before you \
                 {what}.",
                d.number, s.key
            ),
        )),
        st if st.live() => Err(problem(
            "unreconciled",
            format!(
                "Planning session #{} is {}: stop it before you {what}.",
                d.number,
                st.word()
            ),
        )),
        _ => Ok(()),
    }
}

/// Records a delegation: a planning session under the OpenAI profile Alice picked, the child
/// profile she names and her bounded round, with its request key and frozen input. It sends
/// nothing and leaves the run's state as it is.
pub fn start_delegation(
    store: &mut impl Store,
    kernel: &impl Kernel,
    id: &str,
    step: u32,
    profile: &str,
    child_profile: &str,
    round: &str,
) -> Result<Run, Problem> {
    act(store, id, step, |store, n, run| {
        in_state(
            run,
            &[State::Dispatched, State::Building],
            "start a planning session",
        )?;
        settled(run)?;
        delegation_reconciled(run, "start another planning session")?;
        let profiles = session::openai_profiles(kernel);
        if profiles.is_empty() {
            return Err(problem("no-profile", NO_PLANNER));
        }
        if profile.len() > session::NAME_LIMIT || !profiles.iter().any(|p| p.name == profile) {
            return Err(problem(
                "no-profile",
                format!(
                    "`{}` is not an OpenAI profile authorized for the factory mod; pick one of: {}.",
                    session::cut(profile),
                    profiles
                        .iter()
                        .map(|p| p.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
        }
        refused(kernel, profile)?;
        delegation::check_child_profile(child_profile, profile)
            .and_then(|_| delegation::check_round(round))
            .map_err(|m| problem("invalid-field", m))?;
        let input = delegation::input(&run.snapshot, child_profile, round);
        if input.len() > session::INPUT_LIMIT {
            return Err(problem(
                "too-large",
                format!(
                    "The planning session's input is {} bytes, over the kernel's limit of {} for \
                     one call. Nothing was cut or sent: delegate a smaller round.",
                    input.len(),
                    session::INPUT_LIMIT
                ),
            ));
        }
        let number = run.delegations.len() as u32 + 1;
        store.put(
            &format!("run/{n}/delegation-input/{number}"),
            input.as_bytes(),
        );
        run.delegations.push(Delegation {
            number,
            child_profile: child_profile.into(),
            round: round.into(),
            session: Session::new(profile, format!("{}/delegation-{number}", run.id)),
            scanned: 0,
            children: Vec::new(),
            refusals: Vec::new(),
            total: 0,
        });
        Ok(())
    })
}

/// No OpenAI profile is authorized: where Alice allows one.
pub const NO_PLANNER: &str = "No OpenAI profile is authorized for the factory mod: allow an OpenAI \
     planning profile with a model that names the child profile in its delegates, then pick it here.";

/// Sends the latest delegation's pending start, refreshes its planning session and reads its
/// children and refused calls (delegation::sync).
pub fn sync_delegation(
    store: &mut impl Store,
    kernel: &mut impl Kernel,
    id: &str,
    step: u32,
) -> Result<Run, Problem> {
    act(store, id, step, |store, n, run| {
        let refusal = no_delegation(run);
        let d = run.delegations.last_mut().ok_or_else(|| refusal.clone())?;
        let input = store
            .get(&format!("run/{n}/delegation-input/{}", d.number))
            .and_then(|b| String::from_utf8(b).ok())
            .ok_or(refusal)?;
        delegation::sync(kernel, d, &input);
        Ok(())
    })
}

/// Stops the latest delegation's planning session (`cancel`); the kernel cancels its live
/// children (harness 9.7), which this call then reads.
pub fn stop_delegation(
    store: &mut impl Store,
    kernel: &mut impl Kernel,
    id: &str,
    step: u32,
) -> Result<Run, Problem> {
    act(store, id, step, |_, _, run| {
        let refusal = no_delegation(run);
        let d = run.delegations.last_mut().ok_or_else(|| refusal.clone())?;
        let s = &mut d.session;
        let working = s.id.is_some()
            && matches!(s.status, session::Status::Running | session::Status::Waiting);
        if !working {
            // #48: the root has ended but children still count live (a restart left them
            // unknown): Alice clears them by cancelling each one.
            if d.live() == 0 {
                return Err(refusal);
            }
            for c in d.children.iter_mut().filter(|c| c.live) {
                kernel.cancel(&c.session);
                c.live = false;
                c.status = session::Status::Stopped;
                c.reason = Some("Stopped by Alice.".into());
            }
            return Ok(());
        }
        kernel.cancel(s.id.as_deref().unwrap_or_default());
        s.status = session::Status::Stopped;
        s.reason = Some("Stopped by Alice.".into());
        s.asks.clear();
        // The cancel aborts the open calls and cancels the live children (harness 9.7): read
        // them now, as an interrupt of the implementer syncs it, so a later abandon keeps them.
        delegation::sync(kernel, d, "");
        Ok(())
    })
}

/// A page of the transcript of a delegation's planning session or one of its children.
pub fn delegation_transcript(
    store: &impl Store,
    kernel: &impl Kernel,
    id: &str,
    number: u32,
    session_id: &str,
    after: u64,
) -> Result<Page, Problem> {
    let (_, run) = find(store, id)?;
    let known = run.delegations.iter().find(|d| d.number == number).is_some_and(|d| {
        d.session.id.as_deref() == Some(session_id)
            || d.children.iter().any(|c| c.session == session_id)
    });
    if !known {
        return Err(problem(
            "no-session",
            format!(
                "Delegation #{number} of {id} has no session {}.",
                session::cut(session_id)
            ),
        ));
    }
    kernel
        .read(session_id, after, 256)
        .map_err(|e| problem("kernel", session::words(&e)))
}

/// The exact input a review attempt was started with; stores nothing.
pub fn review_input(store: &impl Store, id: &str, attempt: u32) -> Result<String, Problem> {
    let (n, run) = find(store, id)?;
    run.attempts
        .iter()
        .find(|a| a.number == attempt && a.session.is_some())
        .and_then(|_| store.get(&format!("run/{n}/review-input/{attempt}")))
        .and_then(|b| String::from_utf8(b).ok())
        .ok_or_else(|| {
            problem(
                "no-session",
                format!("Attempt #{attempt} of {id} has no review session input."),
            )
        })
}

/// Alice adds a same-head excerpt to the active review, checked before anything is stored; the
/// next sync sends it.
pub fn add_excerpt(
    store: &mut impl Store,
    id: &str,
    step: u32,
    attempt: u32,
    head: &str,
    text: &str,
) -> Result<Run, Problem> {
    act(store, id, step, |store, n, run| {
        in_state(run, &[State::Reviewing], "add an excerpt")?;
        if run.active_review != Some(attempt) {
            return Err(superseded(run, attempt));
        }
        let refusal = no_review(run);
        let a = &run.attempts[attempt as usize - 1];
        let open = a.session.as_ref().is_some_and(|s| {
            s.id.is_some() && (s.status.live() || s.status == session::Status::Usable)
        });
        if !open {
            return Err(refusal);
        }
        let revision = a.evidence.unwrap_or_default();
        let at = load_evidence(store, n, revision).ok_or(refusal)?;
        let head = evidence::check_excerpt(head, text, &at.observation.head, a.excerpts.len())?;
        let input = session::excerpt_input(&head, revision, text);
        if input.len() > session::INPUT_LIMIT {
            return Err(problem(
                "too-large",
                format!(
                    "The excerpt is {} bytes as input, over the kernel's limit of {} for one call: \
                     add a shorter one.",
                    input.len(),
                    session::INPUT_LIMIT
                ),
            ));
        }
        run.attempts[attempt as usize - 1].excerpts.push(Excerpt {
            head,
            text: text.into(),
            sent: false,
        });
        Ok(())
    })
}

/// Stops the active review's session (the kernel's `cancel`).
pub fn stop_review(
    store: &mut impl Store,
    kernel: &mut impl Kernel,
    id: &str,
    step: u32,
) -> Result<Run, Problem> {
    act(store, id, step, |_, _, run| {
        in_state(run, &[State::Reviewing], "stop the reviewer")?;
        let refusal = no_review(run);
        let s = review_session(run)
            .filter(|s| {
                s.id.is_some()
                    && matches!(s.status, session::Status::Running | session::Status::Waiting)
            })
            .ok_or(refusal)?;
        kernel.cancel(s.id.as_deref().expect("a working session has an id"));
        s.status = session::Status::Stopped;
        s.reason = Some("Stopped by Alice.".into());
        s.asks.clear();
        Ok(())
    })
}

/// The active review attempt's session, if it has one.
fn review_session(run: &mut Run) -> Option<&mut Session> {
    let active = run.active_review?;
    run.attempts
        .iter_mut()
        .find(|a| a.number == active)?
        .session
        .as_mut()
}

fn no_review(run: &Run) -> Problem {
    problem(
        "no-session",
        format!("{} has no review session to act on.", run.id),
    )
}

fn superseded(run: &Run, attempt: u32) -> Problem {
    problem(
        "superseded",
        format!(
            "Attempt #{attempt} is not the active review of {}{}: its verdict cannot decide this \
             run.",
            run.id,
            run.active_review
                .map(|a| format!(" (#{a} is)"))
                .unwrap_or_default()
        ),
    )
}

/// Alice confirms the verdict and findings of the active review attempt, checked before anything
/// is stored. An approval of the passing active revision makes the run ready for Alice; a request
/// for changes returns it to building with no active attempt, evidence or review.
pub fn confirm_review(
    store: &mut impl Store,
    kernel: &impl Kernel,
    id: &str,
    step: u32,
    attempt: u32,
    review: &Review,
) -> Result<Run, Problem> {
    act(store, id, step, |store, n, run| {
        in_state(run, &[State::Reviewing], "confirm a review")?;
        if run.active_review != Some(attempt) {
            return Err(superseded(run, attempt));
        }
        let revision = run.attempts[attempt as usize - 1].evidence;
        let current = passing(store, n, run)?;
        if revision != Some(current.revision) {
            return Err(problem(
                "superseded",
                format!("Attempt #{attempt} reviewed another evidence revision."),
            ));
        }
        usable_reply(kernel, &run.attempts[attempt as usize - 1])?;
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

/// A verdict rests only on a usable reply of a review session on the OpenAI backend, with every
/// excerpt Alice added sent and a reply of the reviewer in its transcript (TECHNICAL 1.2: a pending
/// operation or unusable response cannot make a run ready).
fn usable_reply(kernel: &impl Kernel, a: &Attempt) -> Result<(), Problem> {
    let n = a.number;
    let Some(s) = &a.session else {
        return Err(problem(
            "not-usable",
            format!("Review attempt #{n} has no review session: start a fresh review."),
        ));
    };
    if s.status != session::Status::Usable {
        return Err(problem(
            "not-usable",
            format!(
                "Review attempt #{n} is {}: confirm its verdict once its reply is usable.",
                s.status.word()
            ),
        ));
    }
    if s.backend.as_deref() != Some(session::REVIEW_BACKEND) {
        return Err(problem(
            "not-usable",
            format!(
                "Review attempt #{n} ran on backend {}, not {}.",
                s.backend.as_deref().unwrap_or("unknown"),
                session::REVIEW_BACKEND
            ),
        ));
    }
    if a.excerpts.iter().any(|e| !e.sent) {
        return Err(problem(
            "not-usable",
            format!("Review attempt #{n} has an excerpt not sent yet: sync it, then read the reply."),
        ));
    }
    let id = s.id.as_deref().unwrap_or_default();
    match session::has_reply(kernel, id, s.cursor) {
        Ok(true) => Ok(()),
        Ok(false) => Err(problem("not-usable", empty(n))),
        Err(e) => Err(problem("kernel", session::words(&e))),
    }
}

/// A completed review whose transcript holds no message of the reviewer with text has no reply to
/// confirm (review S186 r1, r2). The page gives the same words.
fn empty(n: u32) -> String {
    format!(
        "Review attempt #{n} completed without a reply: its transcript holds no message of the \
         reviewer with text, so there is nothing to confirm. Start a fresh review, or record new \
         evidence."
    )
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

/// Ends the run, which keeps its records; refused while its start is not reconciled or its
/// session is live.
pub fn abandon(store: &mut impl Store, id: &str, step: u32) -> Result<Run, Problem> {
    act(store, id, step, |_, _, run| {
        reconciled(run, "abandon the run")?;
        delegation_reconciled(run, "abandon the run")?;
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
        State::Dispatched => Some(
            "Pick an authorized Claude profile and start the implementer in the checkout.".into(),
        ),
        State::Building => match run
            .active_attempt
            .and_then(|n| run.attempts.get(n as usize - 1))
        {
            None => Some("Start an implementer attempt.".into()),
            Some(a) => a.session.as_ref().map(|s| {
                let words = building(run, a.number, s);
                match checked::words(&a.judge, s.status.live()).filter(|_| a.checked) {
                    Some(judge) => format!("{words} {judge}"),
                    None => words,
                }
            }),
        },
        State::Checking => match active {
            None => Some("Record the PR observation, its diff and the required checks.".into()),
            Some(e) => e.reason().or_else(|| {
                Some(format!(
                    "Start the review of evidence revision {}.",
                    e.revision
                ))
            }),
        },
        State::Reviewing => run
            .active_review
            .and_then(|n| run.attempts.get(n as usize - 1))
            .map(|a| reviewing(a, active)),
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

/// Why a reviewing run waits, by its active review's status; `active` is the revision it reviews.
fn reviewing(a: &Attempt, active: Option<&Evidence>) -> String {
    use session::Status::*;
    let n = a.number;
    let Some(s) = &a.session else {
        return format!("Review attempt #{n} is a stand-in without a session: start a fresh review.");
    };
    let at = match active {
        Some(e) => format!("evidence revision {}, head {}", e.revision, e.observation.head),
        None => format!("evidence revision {}", a.evidence.unwrap_or_default()),
    };
    let cause = s
        .reason
        .as_deref()
        .map(|r| format!(" {r}"))
        .unwrap_or_default();
    let id = s.id.as_deref().unwrap_or("none");
    match s.status {
        Starting => format!(
            "The start of review attempt #{n} (key {}) is not reconciled: sync it.",
            s.key
        ),
        Running => format!("Review attempt #{n} is working on {at}.{cause}"),
        Waiting => format!(
            "Review attempt #{n} asks for a tool, which its profile should not have: stop it and \
             pick a tool-free profile."
        ),
        Usable if s.cursor == 0 => empty(n),
        Usable if a.excerpts.iter().any(|e| !e.sent) => {
            format!("Review attempt #{n} has an excerpt not sent yet: sync it.{cause}")
        }
        Usable => format!(
            "Read the reply of review attempt #{n} on {at} in its transcript, then enter and \
             confirm its verdict and findings."
        ),
        Stopped | Failed | Lost => format!(
            "Review attempt #{n} {}:{cause} Session {id}, last transcript index {}, {at}. Start a \
             fresh review, or record new evidence.",
            match s.status {
                Stopped => "stopped",
                Failed => "failed",
                _ => "is lost",
            },
            s.cursor
        ),
    }
}

/// Why a building run waits, by its active session's status.
fn building(run: &Run, n: u32, s: &Session) -> String {
    use session::Status::*;
    let checkout = run.checkout.as_deref().unwrap_or_default();
    let cause = s
        .reason
        .as_deref()
        .map(|r| format!(" {r}"))
        .unwrap_or_default();
    let id = s.id.as_deref().unwrap_or("none");
    match s.status {
        Starting => format!(
            "The start of attempt #{n} (key {}) is not reconciled: sync it.",
            s.key
        ),
        Running => format!("Implementer attempt #{n} is working.{cause}"),
        Waiting => format!("Implementer attempt #{n} waits for your answer to its tool ask."),
        Usable | Stopped => format!(
            "Attempt #{n} is {}.{cause} Inspect the diff in {checkout}, then advance to checking.",
            s.status.word()
        ),
        Failed | Lost => format!(
            "Attempt #{n} {}:{cause} Session {id}, last transcript index {}. Resolve the cause \
             and start a new attempt.",
            if s.status == Failed { "failed" } else { "is lost" },
            s.cursor
        ),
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

/// For tests: an implementer attempt under the fake's profile `impl`, started at `step` and synced
/// to a usable result at `step + 1`; the run is then at `step + 2`.
#[cfg(test)]
pub fn usable_attempt(store: &mut impl Store, id: &str, step: u32) -> Run {
    let mut kernel = session::Fake::claude(session::DONE);
    start_implementer(store, &kernel, id, step, "impl").unwrap();
    sync_implementer(store, &mut kernel, id, step + 1).unwrap()
}

/// For tests: a review attempt under the fake's OpenAI profile `rev`, started at `step` and synced
/// to a usable reply at `step + 1`; the run is then at `step + 2`.
#[cfg(test)]
pub fn usable_review(store: &mut impl Store, id: &str, step: u32) -> Run {
    let mut kernel = session::Fake::claude(session::DONE).with_reviewer(session::DONE);
    start_review(store, &kernel, id, step, "rev").unwrap();
    sync_review(store, &mut kernel, id, step + 1).unwrap()
}

/// The reviewer's kernel with a reply of the reviewer as the last transcript entry.
#[cfg(test)]
pub fn replied() -> session::Fake {
    session::Fake {
        reply: Some("Approve: the slice holds.".into()),
        ..session::Fake::claude(session::DONE).with_reviewer(session::DONE)
    }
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

    use crate::session::{DONE, Fake, Status as S};

    #[test]
    fn ac4_the_start_is_refused_with_open_decisions() {
        let mut store = Memory::default();
        let k = Fake::claude(DONE);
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
        let one = start_implementer(&mut store, &k, "run-1", 0, "impl").unwrap_err();
        assert_eq!(one.code, "open-decisions");
        assert_eq!(
            one.message,
            "The implementer cannot start: 1 decision is open. Settle every decision in Planning, \
             then dispatch and import a new snapshot, and abandon this run."
        );
        assert!(
            start_implementer(&mut store, &k, "run-2", 0, "impl")
                .unwrap_err()
                .message
                .contains("2 decisions are open")
        );
        for id in ["run-9", "x"] {
            assert_eq!(
                start_implementer(&mut store, &k, id, 0, "impl").unwrap_err().code,
                "no-run"
            );
        }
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
        usable_attempt(&mut store, &id, 2);
        assert_eq!(
            confirm_checkout(&mut store, &id, 4, "/x").unwrap_err().code,
            "wrong-state"
        );
    }

    #[test]
    fn s176_1_ac2_the_start_records_a_starting_attempt_and_sends_nothing() {
        let mut store = Memory::default();
        let k = Fake::claude(DONE);
        let id = settled_run(&mut store);
        assert_eq!(
            start_implementer(&mut store, &k, &id, 0, "impl").unwrap_err().code,
            "no-checkout"
        );
        confirm_checkout(&mut store, &id, 0, "/c").unwrap();
        let run = start_implementer(&mut store, &k, &id, 1, "impl").unwrap();
        assert_eq!((run.state, run.step, run.active_attempt), (State::Building, 2, Some(1)));
        assert_eq!(
            run.attempts,
            vec![Attempt {
                number: 1,
                role: "implementer".into(),
                backend: "claude".into(),
                evidence: None,
                excerpts: vec![],
                session: Some(Session::new("impl", "run-1/attempt-1".into())),
                checked: false,
                judge: Judge::default(),
            }]
        );
        assert!(k.starts.is_empty());
        assert_eq!(
            reason(&run, None).as_deref(),
            Some("The start of attempt #1 (key run-1/attempt-1) is not reconciled: sync it.")
        );
        let again = start_implementer(&mut store, &k, &id, 2, "impl").unwrap_err();
        assert_eq!(again.code, "unreconciled");
        assert!(again.message.contains("run-1/attempt-1"));
    }

    #[test]
    fn s176_1_ac2_unauthorized_or_refused_profiles_store_nothing() {
        let mut store = Memory::default();
        let id = settled_run(&mut store);
        confirm_checkout(&mut store, &id, 0, "/c").unwrap();
        let none = start_implementer(&mut store, &Fake::default(), &id, 1, "impl").unwrap_err();
        assert_eq!((none.code.as_str(), none.message.as_str()), ("no-profile", NO_PROFILE));
        let k = Fake::claude(DONE);
        let other = start_implementer(&mut store, &k, &id, 1, "rev").unwrap_err();
        assert_eq!(other.code, "no-profile");
        assert!(other.message.contains("impl"));
        let mut k = Fake::claude(DONE);
        k.refusals = vec![session::Refusal {
            field: "folder".into(),
            reason: "not absolute".into(),
        }];
        let refused = start_implementer(&mut store, &k, &id, 1, "impl").unwrap_err();
        assert_eq!(refused.code, "refused");
        assert!(refused.message.contains("folder: not absolute"));
        let run = &runs(&store)[0];
        assert_eq!((run.step, run.attempts.len()), (1, 0));
    }

    #[test]
    fn s176_1_ac3_sync_sends_the_start_once_and_records_the_session() {
        let mut store = Memory::default();
        let mut k = Fake::claude(r#"{"state":"running","since":1}"#);
        let id = settled_run(&mut store);
        confirm_checkout(&mut store, &id, 0, "/c").unwrap();
        start_implementer(&mut store, &k, &id, 1, "impl").unwrap();
        let run = sync_implementer(&mut store, &mut k, &id, 2).unwrap();
        let s = run.attempts[0].session.clone().unwrap();
        assert_eq!(
            (s.id.as_deref(), s.backend.as_deref(), s.status, s.cursor, run.step),
            (Some("s1"), Some("claude"), S::Running, 7, 3)
        );
        assert_eq!(k.starts[0].0, "run-1/attempt-1");
        assert_eq!(k.starts[0].3, "/c");
        let same = sync_implementer(&mut store, &mut k, &id, 3).unwrap();
        assert_eq!((same.step, k.starts.len()), (3, 1));
        k.turn(r#"{"state":"waiting","asks":["a1"]}"#);
        let waiting = sync_implementer(&mut store, &mut k, &id, 3).unwrap();
        let s = waiting.attempts[0].session.clone().unwrap();
        assert_eq!((s.status, s.asks), (S::Waiting, vec!["a1".to_string()]));
        assert!(reason(&waiting, None).unwrap().contains("tool ask"));
        assert_eq!(
            advance_to_checking(&mut store, &id, 4).unwrap_err().code,
            "not-usable"
        );
        assert_eq!(abandon(&mut store, &id, 4).unwrap_err().code, "unreconciled");
        k.turn(DONE);
        let usable = sync_implementer(&mut store, &mut k, &id, 4).unwrap();
        assert_eq!(usable.attempts[0].session.as_ref().unwrap().status, S::Usable);
        assert!(reason(&usable, None).unwrap().contains("Inspect the diff in /c"));
        let fresh = start_implementer(&mut store, &k, &id, 5, "impl").unwrap();
        assert_eq!(
            fresh.attempts[1].session.as_ref().unwrap().key,
            "run-1/attempt-2"
        );
        assert_eq!(
            sync_implementer(&mut store, &mut k, "run-9", 0).unwrap_err().code,
            "no-run"
        );
    }

    #[test]
    fn s176_1_ac3_an_uncertain_start_is_sent_again_with_the_same_key() {
        let mut store = Memory::default();
        let mut k = Fake::claude(DONE);
        let id = settled_run(&mut store);
        confirm_checkout(&mut store, &id, 0, "/c").unwrap();
        start_implementer(&mut store, &k, &id, 1, "impl").unwrap();
        // The answer of the first send was lost: the run is still starting, and the next sync
        // sends the same key, which the kernel answers with the session it kept.
        let mut lost = store_clone(&store);
        sync_implementer(&mut lost, &mut k, &id, 2).unwrap();
        let run = sync_implementer(&mut store, &mut k, &id, 2).unwrap();
        assert_eq!(k.starts[0].0, k.starts[1].0);
        assert_eq!(run.attempts[0].session.as_ref().unwrap().id.as_deref(), Some("s1"));
    }

    /// Review r1, F1.1 (adversary): an unreadable turn of a running session does not show that it
    /// stopped, so the attempt stays unreconciled and no second session starts in the checkout.
    #[test]
    fn adv_s176_unreadable_turn_does_not_authorize_replacement() {
        let mut store = Memory::default();
        let mut k = Fake::claude(r#"{"state":"running","since":1}"#);
        let id = settled_run(&mut store);
        confirm_checkout(&mut store, &id, 0, "/c").unwrap();
        start_implementer(&mut store, &k, &id, 1, "impl").unwrap();
        sync_implementer(&mut store, &mut k, &id, 2).unwrap();
        k.turn(r#"{"state":"sleeping"}"#);
        let run = sync_implementer(&mut store, &mut k, &id, 3).unwrap();
        let step = run.step;
        let again = start_implementer(&mut store, &k, &id, step, "impl").unwrap_err();
        assert_eq!(again.code, "unreconciled");
        assert_eq!(abandon(&mut store, &id, step).unwrap_err().code, "unreconciled");
        assert_eq!(k.starts.len(), 1);
        k.turn(DONE);
        let run = sync_implementer(&mut store, &mut k, &id, step).unwrap();
        assert_eq!(run.attempts[0].session.as_ref().unwrap().status, S::Usable);
    }

    fn store_clone(store: &Memory) -> Memory {
        let mut copy = Memory::default();
        for key in ["run/count", "run/1"] {
            if let Some(v) = store.get(key) {
                copy.put(key, &v);
            }
        }
        copy
    }

    #[test]
    fn s176_1_ac5_ac6_transcript_and_answers() {
        let mut store = Memory::default();
        let mut k = Fake::claude(r#"{"state":"waiting","asks":["a1"]}"#);
        let id = settled_run(&mut store);
        confirm_checkout(&mut store, &id, 0, "/c").unwrap();
        start_implementer(&mut store, &k, &id, 1, "impl").unwrap();
        assert_eq!(transcript(&store, &k, &id, 1, 0).unwrap_err().code, "no-session");
        sync_implementer(&mut store, &mut k, &id, 2).unwrap();
        let page = transcript(&store, &k, &id, 1, 5).unwrap();
        assert_eq!((page.entries.len(), page.last), (2, 7));
        assert_eq!(transcript(&store, &k, &id, 2, 0).unwrap_err().code, "no-session");
        assert_eq!(
            answer_ask(&mut store, &mut k, &id, 3, 1, "a9", true).unwrap_err().code,
            "no-ask"
        );
        assert_eq!(
            answer_ask(&mut store, &mut k, &id, 3, 2, "a1", true).unwrap_err().code,
            "no-session"
        );
        let run = answer_ask(&mut store, &mut k, &id, 3, 1, "a1", false).unwrap();
        assert_eq!(run.step, 3);
        assert_eq!(
            k.answers,
            [(
                "s1".into(),
                "run-1/attempt-1/ask/a1".into(),
                "a1".into(),
                r#"{"deny":true}"#.into()
            )]
        );
        k.answer = Some(session::KernelError::Other("busy".into()));
        let busy = answer_ask(&mut store, &mut k, &id, 3, 1, "a1", true).unwrap_err();
        assert_eq!((busy.code.as_str(), busy.message.as_str()), ("kernel", "busy"));
    }

    #[test]
    fn s176_1_ac7_ac8_interrupt_and_stop() {
        let mut store = Memory::default();
        let mut k = Fake::claude(r#"{"state":"running","since":1}"#);
        let id = settled_run(&mut store);
        confirm_checkout(&mut store, &id, 0, "/c").unwrap();
        start_implementer(&mut store, &k, &id, 1, "impl").unwrap();
        assert_eq!(
            stop_implementer(&mut store, &mut k, &id, 2).unwrap_err().code,
            "no-session"
        );
        assert_eq!(abandon(&mut store, &id, 2).unwrap_err().code, "unreconciled");
        assert_eq!(
            advance_to_checking(&mut store, &id, 2).unwrap_err().code,
            "not-usable"
        );
        sync_implementer(&mut store, &mut k, &id, 2).unwrap();
        let run = interrupt_implementer(&mut store, &mut k, &id, 3).unwrap();
        assert_eq!(k.interrupts, ["s1"]);
        assert_eq!(run.attempts[0].session.as_ref().unwrap().status, S::Stopped);
        assert_eq!(
            interrupt_implementer(&mut store, &mut k, &id, 4).unwrap_err().code,
            "no-session"
        );
        start_implementer(&mut store, &k, &id, 4, "impl").unwrap();
        k.turn(r#"{"state":"running","since":1}"#);
        sync_implementer(&mut store, &mut k, &id, 5).unwrap();
        let stopped = stop_implementer(&mut store, &mut k, &id, 6).unwrap();
        let s = stopped.attempts[1].session.clone().unwrap();
        assert_eq!((s.status, s.reason.as_deref()), (S::Stopped, Some("Stopped by Alice.")));
        assert_eq!(k.cancels, ["s1"]);
        let checking = advance_to_checking(&mut store, &id, 7).unwrap();
        assert_eq!(checking.state, State::Checking);
    }

    #[test]
    fn s176_1_ac9_failed_and_lost_attempts_name_the_session() {
        let mut store = Memory::default();
        let mut k = Fake::claude(r#"{"state":"running","since":1}"#);
        let id = settled_run(&mut store);
        confirm_checkout(&mut store, &id, 0, "/c").unwrap();
        assert_eq!(
            reason(&runs(&store)[0], None).as_deref(),
            Some("Pick an authorized Claude profile and start the implementer in the checkout.")
        );
        start_implementer(&mut store, &k, &id, 1, "impl").unwrap();
        sync_implementer(&mut store, &mut k, &id, 2).unwrap();
        k.sessions.clear();
        let lost = sync_implementer(&mut store, &mut k, &id, 3).unwrap();
        let why = reason(&lost, None).unwrap();
        assert!(why.starts_with("Attempt #1 is lost:"), "{why}");
        assert!(why.contains("Session s1, last transcript index 7"), "{why}");
        assert!(abandon(&mut store, &id, 4).is_ok());
    }

    #[test]
    fn s176_1_ac10_an_s174_record_loads_without_sessions() {
        let mut store = Memory::default();
        let old = serde_json::json!({
            "id": "run-1",
            "snapshot": snapshot::parse(&text("[]")).unwrap(),
            "text": text("[]"),
            "state": "building",
            "step": 2,
            "checkout": "/c",
            "attempts": [{"number": 1, "role": "implementer", "backend": "stand-in"}],
            "active_attempt": 1,
        });
        store.put("run/1", old.to_string().as_bytes());
        store.put("run/count", b"1");
        let run = &runs(&store)[0];
        assert_eq!(run.attempts[0].session, None);
        // Review S176 r1, F1.2: a legacy Building attempt has no session to be usable or stopped.
        let refused = advance_to_checking(&mut store, "run-1", 2).unwrap_err();
        assert_eq!(refused.code, "not-usable");
        assert!(refused.message.contains("no implementer session"), "{}", refused.message);
        assert_eq!(runs(&store)[0].state, State::Building);
        let k = Fake::claude(DONE);
        let fresh = start_implementer(&mut store, &k, "run-1", 2, "impl").unwrap();
        assert_eq!(fresh.active_attempt, Some(2));
    }

    #[test]
    fn s173_1_ac3_advance_return_and_abandon() {
        let mut store = Memory::default();
        let k = Fake::claude(DONE);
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
        usable_attempt(&mut store, &id, 1);
        let checking = advance_to_checking(&mut store, &id, 3).unwrap();
        assert_eq!(checking.state, State::Checking);
        assert_eq!(
            start_implementer(&mut store, &k, &id, 4, "impl").unwrap_err().code,
            "wrong-state"
        );
        let back = return_to_building(&mut store, &id, 4).unwrap();
        assert_eq!((back.state, back.active_attempt), (State::Building, None));
        assert_eq!(reason(&back, None).as_deref(), Some("Start an implementer attempt."));
        assert_eq!(
            advance_to_checking(&mut store, &id, 5).unwrap_err().code,
            "no-attempt"
        );
        let done = abandon(&mut store, &id, 5).unwrap();
        assert_eq!((done.state, done.attempts.len()), (State::Abandoned, 1));
        for code in [
            abandon(&mut store, &id, 6).unwrap_err().code,
            start_implementer(&mut store, &k, &id, 6, "impl").unwrap_err().code,
            confirm_checkout(&mut store, &id, 6, "/c").unwrap_err().code,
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
        usable_attempt(store, &id, 1);
        advance_to_checking(store, &id, 3).unwrap();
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
        let one = record_evidence(&mut store, &mut Fake::default(), &id, 4, &input('c')).unwrap();
        assert_eq!((one.state, one.step, one.active_evidence), (State::Checking, 5, Some(1)));
        assert_eq!(
            reason(&one, evidence_of(&store, &one).first()).as_deref(),
            Some("Check `gate` failed: red.")
        );
        let mut later = input('c');
        later.observation.observed_at = "t2".into();
        let same = record_evidence(&mut store, &mut Fake::default(), &id, 5, &later).unwrap();
        assert_eq!(same, one);
        assert_eq!(evidence_of(&store, &same).len(), 1);
        assert_eq!(evidence_of(&store, &same)[0].observation.observed_at, "t1");
        let two = record_evidence(&mut store, &mut Fake::default(), &id, 5, &input('d')).unwrap();
        assert_eq!((two.step, two.active_evidence), (6, Some(2)));
        let all = evidence_of(&store, &two);
        assert_eq!(all.iter().map(|e| e.revision).collect::<Vec<_>>(), vec![2, 1]);
        assert_eq!(all[1].observation.head, "c".repeat(40));
        // Back to building and checking: the identical bundle is a new revision.
        return_to_building(&mut store, &id, 6).unwrap();
        usable_attempt(&mut store, &id, 7);
        advance_to_checking(&mut store, &id, 9).unwrap();
        let three = record_evidence(&mut store, &mut Fake::default(), &id, 10, &input('d')).unwrap();
        assert_eq!(three.active_evidence, Some(3));
        let mut changed = input('d');
        changed.observation.number = 4;
        let fixed = record_evidence(&mut store, &mut Fake::default(), &id, 11, &changed).unwrap_err();
        assert_eq!(fixed.code, "fixed");
        let done = abandon(&mut store, &id, 11).unwrap();
        assert_eq!(evidence_of(&store, &done).len(), 3);
    }

    #[test]
    fn s173_2_ac4_evidence_only_at_checking_and_at_the_current_step() {
        let mut store = Memory::default();
        let id = settled_run(&mut store);
        assert_eq!(
            record_evidence(&mut store, &mut Fake::default(), &id, 0, &input('c')).unwrap_err().code,
            "wrong-state"
        );
        let id = at_checking(&mut store);
        let mut bad = input('c');
        bad.observation.head = "c".repeat(7);
        assert_eq!(
            record_evidence(&mut store, &mut Fake::default(), &id, 4, &bad).unwrap_err().code,
            "invalid-field"
        );
        let run = &runs(&store)[0];
        assert_eq!((run.step, run.evidence_count), (4, 0));
        record_evidence(&mut store, &mut Fake::default(), &id, 4, &input('c')).unwrap();
        assert_eq!(
            record_evidence(&mut store, &mut Fake::default(), &id, 4, &input('d')).unwrap_err().code,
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

    /// The fake kernel with a Claude implementer and an OpenAI reviewer `rev`, both turns completed.
    fn rk() -> Fake {
        Fake::claude(DONE).with_reviewer(DONE)
    }

    /// Starts a review at `step` and syncs it to a usable reply; the run is then at `step + 2`.
    fn review(store: &mut Memory, id: &str, step: u32) -> Run {
        usable_review(store, id, step)
    }

    /// A run at reviewing on passing revision 1, its usable review attempt #2, at step 7.
    fn at_reviewing(store: &mut Memory) -> String {
        let id = at_checking(store);
        record_evidence(store, &mut rk(), &id, 4, &passing_input('c')).unwrap();
        review(store, &id, 5);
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
        let k = rk();
        let id = at_checking(&mut store);
        assert_eq!(start_review(&mut store, &k, &id, 4, "rev").unwrap_err().code, "no-evidence");
        record_evidence(&mut store, &mut rk(), &id, 4, &input('c')).unwrap();
        let failing = start_review(&mut store, &k, &id, 5, "rev").unwrap_err();
        assert_eq!(
            (failing.code.as_str(), failing.message.as_str()),
            ("not-passing", "Evidence revision 1 is not passing: Check `gate` failed: red.")
        );
        let run = record_evidence(&mut store, &mut rk(), &id, 5, &passing_input('c')).unwrap();
        assert_eq!(
            reason(&run, evidence_of(&store, &run).first()).as_deref(),
            Some("Start the review of evidence revision 2.")
        );
        let run = start_review(&mut store, &k, &id, 6, "rev").unwrap();
        assert_eq!((run.state, run.active_review, run.step), (State::Reviewing, Some(2), 7));
        assert_eq!(
            run.attempts[1],
            Attempt {
                number: 2,
                role: "reviewer".into(),
                backend: "openai".into(),
                evidence: Some(2),
                session: Some(Session::new("rev", "run-1/attempt-2".into())),
                excerpts: vec![],
                checked: false,
                judge: Judge::default(),
            }
        );
        assert_eq!(run.active_attempt, Some(1));
        let fresh = settled_run(&mut store);
        assert_eq!(start_review(&mut store, &k, &fresh, 0, "rev").unwrap_err().code, "wrong-state");
    }

    #[test]
    fn s174_1_ac2_an_approval_makes_the_run_ready() {
        let mut store = Memory::default();
        let id = at_reviewing(&mut store);
        let wrong = confirm_review(&mut store, &replied(), &id, 7, 1, &approve()).unwrap_err();
        assert_eq!(wrong.code, "superseded");
        assert_eq!(
            wrong.message,
            "Attempt #1 is not the active review of run-1 (#2 is): its verdict cannot decide this run."
        );
        let run = confirm_review(&mut store, &replied(), &id, 7, 2, &approve()).unwrap();
        assert_eq!((run.state, run.step, run.active_review), (State::Ready, 8, Some(2)));
        assert_eq!(review_of(&store, &run, 2), Some(approve()));
        assert!(reason(&run, evidence_of(&store, &run).first())
            .unwrap()
            .starts_with(&format!("Ready for Alice: recheck head {} of PR #3", "c".repeat(40))));
        assert_eq!(
            confirm_review(&mut store, &replied(), &id, 8, 2, &approve()).unwrap_err().code,
            "wrong-state"
        );
    }

    #[test]
    fn s174_1_ac2_a_request_for_changes_returns_to_building() {
        let mut store = Memory::default();
        let id = at_reviewing(&mut store);
        let run = confirm_review(&mut store, &replied(), &id, 7, 2, &changes()).unwrap();
        assert_eq!(run.state, State::Building);
        assert_eq!(
            (run.active_attempt, run.active_evidence, run.active_review),
            (None, None, None)
        );
        assert_eq!(review_of(&store, &run, 2), Some(changes()));
        usable_attempt(&mut store, &id, 8);
        advance_to_checking(&mut store, &id, 10).unwrap();
        let next = record_evidence(&mut store, &mut rk(), &id, 11, &passing_input('c')).unwrap();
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
            confirm_review(&mut store, &replied(), &id, 7, 2, &empty).unwrap_err().code,
            "invalid-field"
        );
        let run = runs(&store).remove(0);
        assert_eq!((run.state, run.step), (State::Reviewing, 7));
        assert_eq!(review_of(&store, &run, 2), None);
    }

    #[test]
    fn s174_1_ac4_a_changed_observation_goes_back_to_checking() {
        let mut store = Memory::default();
        let id = at_reviewing(&mut store);
        let same = record_evidence(&mut store, &mut rk(), &id, 7, &passing_input('c')).unwrap();
        assert_eq!((same.state, same.step), (State::Reviewing, 7));
        let back = record_evidence(&mut store, &mut rk(), &id, 7, &passing_input('d')).unwrap();
        assert_eq!((back.state, back.active_review, back.active_evidence), (State::Checking, None, Some(2)));
        // The attempt keeps its revision and can no longer be confirmed.
        assert_eq!(back.attempts[1].evidence, Some(1));
        assert_eq!(
            confirm_review(&mut store, &replied(), &id, 8, 2, &approve()).unwrap_err().code,
            "wrong-state"
        );
        // From ready too.
        review(&mut store, &id, 8);
        confirm_review(&mut store, &replied(), &id, 10, 3, &approve()).unwrap();
        let back = record_evidence(&mut store, &mut rk(), &id, 11, &passing_input('e')).unwrap();
        assert_eq!((back.state, back.active_review), (State::Checking, None));
    }

    #[test]
    fn s174_1_ac1_a_fresh_review_supersedes_and_removes_readiness() {
        let mut store = Memory::default();
        let id = at_reviewing(&mut store);
        let again = review(&mut store, &id, 7);
        assert_eq!((again.state, again.active_review), (State::Reviewing, Some(3)));
        assert_eq!(
            confirm_review(&mut store, &replied(), &id, 9, 2, &approve()).unwrap_err().code,
            "superseded"
        );
        confirm_review(&mut store, &replied(), &id, 9, 3, &approve()).unwrap();
        let fresh = review(&mut store, &id, 10);
        assert_eq!((fresh.state, fresh.active_review), (State::Reviewing, Some(4)));
        // A stale page action cannot restore readiness.
        assert_eq!(
            confirm_review(&mut store, &replied(), &id, 11, 4, &approve()).unwrap_err().code,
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
            record_merge(&mut store, &id, 7, &receipt()).unwrap_err().code,
            "wrong-state"
        );
        confirm_review(&mut store, &replied(), &id, 7, 2, &approve()).unwrap();
        let mut other = receipt();
        other.approved_head = "d".repeat(40);
        let refused = record_merge(&mut store, &id, 8, &other).unwrap_err();
        assert_eq!(refused.code, "invalid-field");
        assert!(refused.message.starts_with("`approved-head` must be the head approved at evidence revision 1"));
        let mut other = receipt();
        other.number = 4;
        assert_eq!(
            record_merge(&mut store, &id, 8, &other).unwrap_err().message,
            "`number` must be the approved PR, #3"
        );
        assert_eq!(runs(&store)[0].state, State::Ready);
        let run = record_merge(&mut store, &id, 8, &receipt()).unwrap();
        assert_eq!(run.state, State::Merged);
        let merge = run.merge.clone().unwrap();
        assert_eq!(merge.repository, "https://github.com/a/b");
        assert_eq!((merge.approved_head, merge.merge_commit), ("c".repeat(40), "f".repeat(40)));
        for code in [
            abandon(&mut store, &id, 9).unwrap_err(),
            record_merge(&mut store, &id, 9, &receipt()).unwrap_err(),
            start_review(&mut store, &rk(), &id, 9, "rev").unwrap_err(),
        ] {
            assert_eq!((code.code.as_str(), code.message.as_str()), ("terminal", "run-1 is merged"));
        }
        assert_eq!(runs(&store)[0], run);
    }

    /// A run at checking on passing revision 1 in the checkout `/Users/alice/secret`, at step 5.
    fn passing_run(store: &mut Memory) -> String {
        let id = settled_run(store);
        confirm_checkout(store, &id, 0, "/Users/alice/secret").unwrap();
        usable_attempt(store, &id, 1);
        advance_to_checking(store, &id, 3).unwrap();
        record_evidence(store, &mut rk(), &id, 4, &passing_input('c')).unwrap();
        id
    }

    #[test]
    fn s186_1_ac1_only_openai_profiles_in_the_kernels_order() {
        let mut k = rk();
        k.profiles.push(session::ProfileInfo {
            name: "rev2".into(),
            backend: "openai".into(),
            model: None,
        });
        let names: Vec<_> = reviewer_profiles(&k).into_iter().map(|p| p.name).collect();
        assert_eq!(names, ["rev", "rev2"]);
        assert!(reviewer_profiles(&Fake::claude(DONE)).is_empty());
    }

    #[test]
    fn s186_1_ac2_start_review_refusals_store_and_send_nothing() {
        let mut store = Memory::default();
        let id = passing_run(&mut store);
        let none = start_review(&mut store, &Fake::claude(DONE), &id, 5, "rev").unwrap_err();
        assert_eq!((none.code.as_str(), none.message.as_str()), ("no-profile", NO_REVIEWER));
        let other = start_review(&mut store, &rk(), &id, 5, "impl").unwrap_err();
        assert_eq!(other.code, "no-profile");
        assert!(other.message.contains("pick one of: rev."), "{}", other.message);
        let mut k = rk();
        k.refusals = vec![session::Refusal {
            field: "model".into(),
            reason: "missing".into(),
        }];
        let refused = start_review(&mut store, &k, &id, 5, "rev").unwrap_err();
        assert_eq!(
            (refused.code.as_str(), refused.message.as_str()),
            ("refused", "The kernel refuses profile rev: model: missing.")
        );
        assert_eq!(runs(&store)[0].step, 5);
        assert!(store.get("run/1/review-input/2").is_none());
        let k = rk();
        let run = start_review(&mut store, &k, &id, 5, "rev").unwrap();
        assert!(k.plain.is_empty(), "the start sends nothing");
        assert_eq!((run.state, run.step, run.active_review), (State::Reviewing, 6, Some(2)));
        assert_eq!(run.attempts[1].session.as_ref().unwrap().status, S::Starting);
        assert!(store.get("run/1/review-input/2").is_some());
        // A fresh review while the start is unreconciled.
        let busy = start_review(&mut store, &k, &id, 6, "rev").unwrap_err();
        assert_eq!(busy.code, "unreconciled");
        assert!(busy.message.contains("run-1/attempt-2"), "{}", busy.message);
    }

    #[test]
    fn s186_1_ac2_an_input_over_the_kernels_limit_is_refused_uncut() {
        let mut store = Memory::default();
        let id = settled_run(&mut store);
        confirm_checkout(&mut store, &id, 0, "/c").unwrap();
        usable_attempt(&mut store, &id, 1);
        advance_to_checking(&mut store, &id, 3).unwrap();
        let mut big = passing_input('c');
        big.diff = "x".repeat(evidence::DIFF_LIMIT);
        record_evidence(&mut store, &mut rk(), &id, 4, &big).unwrap();
        let too = start_review(&mut store, &rk(), &id, 5, "rev").unwrap_err();
        assert_eq!(too.code, "too-large");
        assert!(too.message.contains("smaller slice or evidence package"), "{}", too.message);
        assert_eq!(runs(&store)[0].state, State::Checking);
        assert!(store.get("run/1/review-input/2").is_none());
    }

    #[test]
    fn s186_1_ac3_the_review_input_is_the_evidence_without_the_checkout() {
        let mut store = Memory::default();
        let id = passing_run(&mut store);
        start_review(&mut store, &rk(), &id, 5, "rev").unwrap();
        let text = review_input(&store, &id, 2).unwrap();
        let blocks: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(blocks.as_array().unwrap().len(), 1);
        let body = blocks[0]["text"].as_str().unwrap();
        assert!(body.chars().next().unwrap().is_alphabetic());
        for part in [
            "slice S1",
            "https://github.com/a/b",
            "Scope:\nx",
            "1. y",
            "1. a",
            "PR #3",
            "into main",
            "from branch s",
            &"c".repeat(40),
            "Evidence revision 1",
            "- gate: pass (r): green",
            "\nd\n",
            "approve or request changes",
        ] {
            assert!(body.contains(part), "{part}: {body}");
        }
        assert!(!body.contains("/Users/alice"), "{body}");
        assert_eq!(review_input(&store, &id, 1).unwrap_err().code, "no-session");
        assert_eq!(review_input(&store, &id, 9).unwrap_err().code, "no-session");
        assert_eq!(review_input(&store, "run-9", 2).unwrap_err().code, "no-run");
    }

    #[test]
    fn s186_1_ac4_sync_review_starts_without_a_folder_and_holds_no_stream() {
        let mut store = Memory::default();
        let id = passing_run(&mut store);
        let mut k = rk();
        start_review(&mut store, &k, &id, 5, "rev").unwrap();
        let input = review_input(&store, &id, 2).unwrap();
        let run = sync_review(&mut store, &mut k, &id, 6).unwrap();
        assert_eq!(
            k.plain,
            [("run-1/attempt-2".into(), "rev".into(), "{}".into(), input)]
        );
        assert!(k.starts.is_empty() && k.attaches.is_empty());
        let s = run.attempts[1].session.clone().unwrap();
        assert_eq!(
            (s.id.as_deref(), s.backend.as_deref(), s.status, s.stream),
            (Some("r1"), Some("openai"), S::Usable, None)
        );
        assert_eq!(run.step, 7);
        let again = sync_review(&mut store, &mut k, &id, 7).unwrap();
        assert_eq!((again.step, k.plain.len()), (7, 1), "an unchanged record keeps the step");
        assert_eq!(sync_review(&mut store, &mut k, "run-1", 6).unwrap_err().code, "stale");
    }

    #[test]
    fn s186_1_ac4_another_backend_a_workspace_or_a_refused_start_fail() {
        for case in 0..3 {
            let mut store = Memory::default();
            let id = passing_run(&mut store);
            let mut k = rk();
            match case {
                0 => k.session("r1").backend = "claude".into(),
                1 => k.session("r1").workspace = Some("/w".into()),
                _ => k.review_start = Some(Err(session::KernelError::Other("backend (no account)".into()))),
            }
            start_review(&mut store, &k, &id, 5, "rev").unwrap();
            let run = sync_review(&mut store, &mut k, &id, 6).unwrap();
            let s = run.attempts[1].session.clone().unwrap();
            assert_eq!(s.status, S::Failed, "{case}");
            let reason = s.reason.unwrap();
            let expected = ["runs on backend claude, not openai", "a reviewer has no checkout", "backend (no account)"];
            assert!(reason.contains(expected[case]), "{reason}");
            assert_eq!(
                confirm_review(&mut store, &replied(), &id, 7, 2, &approve()).unwrap_err().code,
                "not-usable"
            );
            // A failed review can be started afresh.
            assert!(start_review(&mut store, &rk(), &id, 7, "rev").is_ok());
        }
    }

    #[test]
    fn s186_1_ac5_excerpts_refer_to_the_reviewed_head_and_are_sent_by_sync() {
        let mut store = Memory::default();
        let id = passing_run(&mut store);
        let mut k = rk();
        start_review(&mut store, &k, &id, 5, "rev").unwrap();
        let head = "c".repeat(40);
        assert_eq!(
            add_excerpt(&mut store, &id, 6, 2, &head, "x").unwrap_err().code,
            "no-session",
            "not before the start is reconciled"
        );
        sync_review(&mut store, &mut k, &id, 6).unwrap();
        let other = add_excerpt(&mut store, &id, 7, 2, &"d".repeat(40), "x").unwrap_err();
        assert_eq!(other.code, "invalid-field");
        assert!(other.message.starts_with("`head` must be the reviewed head"), "{}", other.message);
        assert_eq!(add_excerpt(&mut store, &id, 7, 2, &head, " ").unwrap_err().code, "invalid-field");
        assert_eq!(add_excerpt(&mut store, &id, 7, 1, &head, "x").unwrap_err().code, "superseded");
        let huge = "\u{1}".repeat(session::INPUT_LIMIT / 3);
        assert_eq!(add_excerpt(&mut store, &id, 7, 2, &head, &huge).unwrap_err().code, "too-large");
        assert_eq!(runs(&store)[0].step, 7);
        let run = add_excerpt(&mut store, &id, 7, 2, &"C".repeat(40), "the log line").unwrap();
        assert_eq!(
            run.attempts[1].excerpts,
            [Excerpt { head: head.clone(), text: "the log line".into(), sent: false }]
        );
        assert!(k.says.is_empty(), "add-excerpt sends nothing");
        assert!(reason(&run, evidence_of(&store, &run).first()).unwrap().contains("not sent yet"));
        assert_eq!(confirm_review(&mut store, &replied(), &id, 8, 2, &approve()).unwrap_err().code, "not-usable");
        k.say = Some(session::KernelError::Other("busy".into()));
        let run = sync_review(&mut store, &mut k, &id, 8).unwrap();
        assert!(!run.attempts[1].excerpts[0].sent);
        k.say = None;
        let run = sync_review(&mut store, &mut k, &id, run.step).unwrap();
        assert_eq!(k.says.len(), 1);
        let (session, key, input) = &k.says[0];
        assert_eq!((session.as_str(), key.as_str()), ("r1", "run-1/attempt-2/excerpt-1"));
        assert!(input.contains(&head) && input.contains("the log line"), "{input}");
        assert!(run.attempts[1].excerpts[0].sent);
        sync_review(&mut store, &mut k, &id, run.step).unwrap();
        assert_eq!(k.says.len(), 1, "a sent excerpt is not sent again");
        for _ in 1..evidence::EXCERPTS_LIMIT {
            let step = runs(&store)[0].step;
            add_excerpt(&mut store, &id, step, 2, &head, "more").unwrap();
        }
        let step = runs(&store)[0].step;
        let full = add_excerpt(&mut store, &id, step, 2, &head, "more").unwrap_err();
        assert!(full.message.starts_with("`excerpts`"), "{}", full.message);
    }

    #[test]
    fn s186_1_ac6_ac8_stop_supersede_and_abandon() {
        let mut store = Memory::default();
        let id = passing_run(&mut store);
        let running = r#"{"state":"running","since":1}"#;
        let mut k = Fake::claude(DONE).with_reviewer(running);
        start_review(&mut store, &k, &id, 5, "rev").unwrap();
        // An unreconciled start blocks new evidence and abandon.
        let refused = record_evidence(&mut store, &mut k, &id, 6, &passing_input('d')).unwrap_err();
        assert_eq!(refused.code, "unreconciled");
        assert_eq!(abandon(&mut store, &id, 6).unwrap_err().code, "unreconciled");
        assert_eq!(stop_review(&mut store, &mut k, &id, 6).unwrap_err().code, "no-session");
        let run = sync_review(&mut store, &mut k, &id, 6).unwrap();
        assert_eq!(run.attempts[1].session.as_ref().unwrap().status, S::Running);
        assert!(reason(&run, evidence_of(&store, &run).first())
            .unwrap()
            .starts_with("Review attempt #2 is working on evidence revision 1, head ccc"));
        assert_eq!(abandon(&mut store, &id, 7).unwrap_err().code, "unreconciled");
        assert_eq!(start_review(&mut store, &k, &id, 7, "rev").unwrap_err().code, "unreconciled");
        // A new revision stops the live review of the older one.
        let back = record_evidence(&mut store, &mut k, &id, 7, &passing_input('d')).unwrap();
        assert_eq!(k.cancels, ["r1"]);
        let s = back.attempts[1].session.clone().unwrap();
        assert_eq!(
            (s.status, s.reason.as_deref()),
            (S::Stopped, Some("Superseded by evidence revision 2."))
        );
        assert_eq!((back.state, back.active_review), (State::Checking, None));
        // Stop from Foreman.
        start_review(&mut store, &k, &id, 8, "rev").unwrap();
        sync_review(&mut store, &mut k, &id, 9).unwrap();
        let stopped = stop_review(&mut store, &mut k, &id, 10).unwrap();
        let s = stopped.attempts[2].session.clone().unwrap();
        assert_eq!((s.status, s.reason.as_deref()), (S::Stopped, Some("Stopped by Alice.")));
        assert_eq!(k.cancels, ["r1", "r1"]);
        let why = reason(&stopped, evidence_of(&store, &stopped).first()).unwrap();
        assert!(why.starts_with("Review attempt #3 stopped: Stopped by Alice. Session r1"), "{why}");
        assert!(why.contains("evidence revision 2, head dddd"), "{why}");
        assert_eq!(confirm_review(&mut store, &replied(), &id, 11, 3, &approve()).unwrap_err().code, "not-usable");
        assert_eq!(abandon(&mut store, &id, 11).unwrap().state, State::Abandoned);
    }

    #[test]
    fn s186_1_ac7_ac9_a_verdict_rests_on_a_usable_reply() {
        let mut store = Memory::default();
        let id = passing_run(&mut store);
        let k = rk();
        start_review(&mut store, &k, &id, 5, "rev").unwrap();
        let run = runs(&store).remove(0);
        assert!(reason(&run, None).unwrap().contains("(key run-1/attempt-2) is not reconciled"));
        let not = confirm_review(&mut store, &replied(), &id, 6, 2, &approve()).unwrap_err();
        assert_eq!(
            (not.code.as_str(), not.message.as_str()),
            ("not-usable", "Review attempt #2 is starting: confirm its verdict once its reply is usable.")
        );
        let mut k = Fake::claude(DONE).with_reviewer(r#"{"state":"waiting","asks":["a1"]}"#);
        let run = sync_review(&mut store, &mut k, &id, 6).unwrap();
        assert!(reason(&run, None).unwrap().contains("asks for a tool"));
        k.session("r1").turn = DONE.into();
        let run = sync_review(&mut store, &mut k, &id, 7).unwrap();
        assert!(reason(&run, evidence_of(&store, &run).first())
            .unwrap()
            .starts_with("Read the reply of review attempt #2 on evidence revision 1"));
        assert_eq!(confirm_review(&mut store, &replied(), &id, 8, 2, &approve()).unwrap().state, State::Ready);
    }

    #[test]
    fn s186_1_ac10_kernel_answers_are_bounded() {
        let mut store = Memory::default();
        let id = passing_run(&mut store);
        let mut k = rk();
        k.review_start = Some(Ok("r".repeat(65)));
        start_review(&mut store, &k, &id, 5, "rev").unwrap();
        let run = sync_review(&mut store, &mut k, &id, 6).unwrap();
        let s = run.attempts[1].session.clone().unwrap();
        assert_eq!((s.status, s.id), (S::Failed, None));
        let mut k = rk();
        k.review_start = Some(Err(session::KernelError::Other("é".repeat(2000))));
        start_review(&mut store, &k, &id, 7, "rev").unwrap();
        let run = sync_review(&mut store, &mut k, &id, 8).unwrap();
        assert!(run.attempts[2].session.clone().unwrap().reason.unwrap().len() <= session::REASON);
    }

    #[test]
    fn s186_1_ac11_an_s174_stand_in_review_still_loads() {
        let mut store = Memory::default();
        let id = passing_run(&mut store);
        let mut run = runs(&store).remove(0);
        let mut v = serde_json::to_value(&run).unwrap();
        v["attempts"].as_array_mut().unwrap().push(serde_json::json!(
            {"number": 2, "role": "reviewer", "backend": "stand-in", "evidence": 1}
        ));
        v["attempts"][0].as_object_mut().unwrap().remove("excerpts");
        v["active_review"] = serde_json::json!(2);
        v["state"] = serde_json::json!("reviewing");
        store.put("run/1", &serde_json::to_vec(&v).unwrap());
        run = runs(&store).remove(0);
        assert_eq!((run.attempts[1].session.clone(), run.attempts[1].excerpts.len()), (None, 0));
        assert!(reason(&run, None).unwrap().contains("is a stand-in without a session"));
        assert_eq!(
            confirm_review(&mut store, &replied(), &id, run.step, 2, &approve()).unwrap_err().code,
            "not-usable"
        );
        assert_eq!(sync_review(&mut store, &mut rk(), &id, run.step).unwrap_err().code, "no-session");
        assert!(start_review(&mut store, &rk(), &id, run.step, "rev").is_ok());
    }

    /// Review S186 r1 F1.1: a completed review with an empty transcript has no reply to approve.
    #[test]
    fn r1_f1_1_an_empty_reply_is_not_usable() {
        let mut store = Memory::default();
        let id = passing_run(&mut store);
        let mut k = rk();
        k.last = 0;
        start_review(&mut store, &k, &id, 5, "rev").unwrap();
        let run = sync_review(&mut store, &mut k, &id, 6).unwrap();
        let s = run.attempts[1].session.clone().unwrap();
        assert_eq!((s.status, s.cursor), (S::Usable, 0));
        let not = confirm_review(&mut store, &k, &id, 7, 2, &approve()).unwrap_err();
        assert_eq!(not.code, "not-usable", "{}", not.message);
        assert!(!reason(&runs(&store)[0], None).unwrap().starts_with("Read the reply"));
    }

    /// Review S186 r2 F2.1: a cursor past an entry without reviewer text is still an empty reply.
    #[test]
    fn r2_f2_1_an_entry_without_reviewer_text_is_not_a_reply() {
        let mut store = Memory::default();
        let id = passing_run(&mut store);
        let mut k = rk();
        k.last = 1;
        start_review(&mut store, &k, &id, 5, "rev").unwrap();
        let run = sync_review(&mut store, &mut k, &id, 6).unwrap();
        let s = run.attempts[1].session.clone().unwrap();
        assert_eq!((s.status, s.cursor), (S::Usable, 1));
        let not = confirm_review(&mut store, &k, &id, 7, 2, &approve()).unwrap_err();
        assert_eq!(not.code, "not-usable", "{}", not.message);
    }

    /// Review S186 r1 F1.2: an excerpt is sent only to a reviewer revalidated on this sync.
    #[test]
    fn r1_f1_2_the_reviewer_is_revalidated_before_an_excerpt_is_sent() {
        let head = "c".repeat(40);
        for change in ["backend", "workspace"] {
            let mut store = Memory::default();
            let id = passing_run(&mut store);
            let mut k = rk();
            start_review(&mut store, &k, &id, 5, "rev").unwrap();
            sync_review(&mut store, &mut k, &id, 6).unwrap();
            add_excerpt(&mut store, &id, 7, 2, &head, "the log line").unwrap();
            match change {
                "backend" => k.session("r1").backend = "claude".into(),
                _ => k.session("r1").workspace = Some("/w".into()),
            }
            let run = sync_review(&mut store, &mut k, &id, 8).unwrap();
            assert!(k.says.is_empty(), "{change}: no say to a changed session");
            assert!(!run.attempts[1].excerpts[0].sent, "{change}");
            assert_eq!(run.attempts[1].session.clone().unwrap().status, S::Failed, "{change}");
        }
    }

    /// Review S186 r1 F1.3: a failed excerpt keeps the kernel's reason in the returned session.
    #[test]
    fn r1_f1_3_a_failed_excerpt_keeps_the_kernels_reason() {
        let mut store = Memory::default();
        let id = passing_run(&mut store);
        let mut k = rk();
        start_review(&mut store, &k, &id, 5, "rev").unwrap();
        sync_review(&mut store, &mut k, &id, 6).unwrap();
        add_excerpt(&mut store, &id, 7, 2, &"c".repeat(40), "x").unwrap();
        k.say = Some(session::KernelError::Other("busy".into()));
        let run = sync_review(&mut store, &mut k, &id, 8).unwrap();
        assert!(!run.attempts[1].excerpts[0].sent);
        let why = run.attempts[1].session.clone().unwrap().reason.unwrap_or_default();
        assert!(why.contains("busy"), "{why:?}");
        assert!(reason(&run, None).unwrap().contains("busy"));
    }

    /// The kernel of a delegation: the reviewer's kernel with an OpenAI profile `fore`, the
    /// planning session p1 (its start), whose transcript holds child c1 of call k1.
    fn dk() -> Fake {
        let mut k = rk();
        k.profiles.push(session::ProfileInfo {
            name: "fore".into(),
            backend: "openai".into(),
            model: Some("gpt".into()),
        });
        k.review_start = Some(Ok("p1".into()));
        for (id, profile) in [("p1", "rev"), ("c1", "fore")] {
            k.sessions.push(session::SessionInfo {
                id: id.into(),
                profile: profile.into(),
                backend: "openai".into(),
                workspace: None,
                turn: r#"{"state":"running","since":1}"#.into(),
            });
        }
        k.transcripts.push((
            "p1".into(),
            vec![r#"{"v":1,"i":2,"kind":"child","body":{"session":"c1","toolCallId":"k1"}}"#.into()],
        ));
        k
    }

    #[test]
    fn s208_1_ac2_start_delegation_refusals_store_and_send_nothing() {
        let mut store = Memory::default();
        let open = import(&mut store, &text(r#"[{"status":"open","text":"a"}]"#)).unwrap().id;
        let id = settled_run(&mut store);
        let k = dk();
        let code = |r: Result<Run, Problem>| r.unwrap_err().code;
        assert_eq!(code(start_delegation(&mut store, &k, &open, 0, "rev", "fore", "r")), "open-decisions");
        assert_eq!(code(start_delegation(&mut store, &Fake::claude(DONE), &id, 0, "rev", "fore", "r")), "no-profile");
        assert_eq!(code(start_delegation(&mut store, &k, &id, 0, "impl", "fore", "r")), "no-profile");
        assert_eq!(code(start_delegation(&mut store, &k, &id, 0, "rev", "rev", "r")), "invalid-field");
        assert_eq!(code(start_delegation(&mut store, &k, &id, 0, "rev", "", "r")), "invalid-field");
        assert_eq!(code(start_delegation(&mut store, &k, &id, 0, "rev", "fore", "")), "invalid-field");
        let mut refusing = dk();
        refusing.refusals = vec![session::Refusal { field: "model".into(), reason: "none".into() }];
        assert_eq!(code(start_delegation(&mut store, &refusing, &id, 0, "rev", "fore", "r")), "refused");
        assert!(runs(&store)[0].delegations.is_empty());
        assert!(store.get("run/2/delegation-input/1").is_none());
        let run = start_delegation(&mut store, &k, &id, 0, "rev", "fore", "Cut the briefs.").unwrap();
        assert_eq!(run.state, State::Dispatched, "the state is unchanged");
        assert_eq!(run.step, 1);
        let d = &run.delegations[0];
        assert_eq!((d.number, d.child_profile.as_str(), d.session.key.as_str()), (1, "fore", "run-2/delegation-1"));
        assert_eq!(d.session.status, S::Starting);
        assert!(store.get("run/2/delegation-input/1").is_some());
        assert!(k.plain.is_empty(), "nothing is sent");
        assert_eq!(code(start_delegation(&mut store, &k, &id, 1, "rev", "fore", "r")), "unreconciled");
        assert_eq!(code(abandon(&mut store, &id, 1)), "unreconciled");
    }

    #[test]
    fn s208_1_ac4_ac9_ac10_sync_stop_and_transcripts() {
        let mut store = Memory::default();
        let id = settled_run(&mut store);
        let mut k = dk();
        assert_eq!(sync_delegation(&mut store, &mut k, &id, 0).unwrap_err().code, "no-session");
        start_delegation(&mut store, &k, &id, 0, "rev", "fore", "Cut the briefs.").unwrap();
        let run = sync_delegation(&mut store, &mut k, &id, 1).unwrap();
        assert_eq!(k.plain[0].0, "run-1/delegation-1");
        assert!(k.plain[0].3.contains("Cut the briefs."));
        let d = &run.delegations[0];
        assert_eq!(d.session.id.as_deref(), Some("p1"));
        assert_eq!((d.live(), d.total), (1, 1));
        assert_eq!(d.children[0].profile.as_deref(), Some("fore"));
        assert_eq!(abandon(&mut store, &id, 2).unwrap_err().code, "unreconciled");
        assert!(delegation_transcript(&store, &k, &id, 1, "c1", 0).is_ok());
        assert!(delegation_transcript(&store, &k, &id, 1, "p1", 0).is_ok());
        assert_eq!(delegation_transcript(&store, &k, &id, 1, "s1", 0).unwrap_err().code, "no-session");
        assert_eq!(delegation_transcript(&store, &k, &id, 2, "c1", 0).unwrap_err().code, "no-session");
        // The kernel's cancel aborts the open call and cancels the child (harness 9.7); the stop
        // reads it. The `aborted` text names no session (review S208 r2), but the kernel no longer
        // lists the child as running, so after the Stop it is not live (review S208 r3 F3.1).
        for s in &mut k.sessions {
            s.turn = r#"{"state":"idle","stop":{"kind":"interrupted"}}"#.into();
        }
        k.transcripts[0].1.push(
            r#"{"v":1,"i":3,"kind":"tool","body":{"toolCallId":"k1","title":"task","status":"failed","content":[{"type":"content","content":{"type":"text","text":"aborted"}}]}}"#.into(),
        );
        let run = stop_delegation(&mut store, &mut k, &id, 2).unwrap();
        assert_eq!(k.cancels, ["p1"]);
        assert_eq!(run.delegations[0].session.status, S::Stopped);
        assert_eq!(run.delegations[0].scanned, 3, "the stop read the transcript");
        assert_eq!(run.delegations[0].children[0].ended, None);
        assert_eq!(run.delegations[0].children[0].status, S::Stopped);
        assert_eq!((run.delegations[0].live(), run.delegations[0].total), (0, 1));
        assert!(run.delegations[0].session.reason.as_deref().unwrap().contains("index 3"));
        assert_eq!(stop_delegation(&mut store, &mut k, &id, 3).unwrap_err().code, "no-session");
        assert_eq!(abandon(&mut store, &id, 3).unwrap().state, State::Abandoned);
    }

    #[test]
    fn s208_1_ac11_a_child_is_never_the_reviewer() {
        let mut store = Memory::default();
        let id = settled_run(&mut store);
        let mut k = dk();
        start_delegation(&mut store, &k, &id, 0, "rev", "fore", "Cut the briefs.").unwrap();
        sync_delegation(&mut store, &mut k, &id, 1).unwrap();
        confirm_checkout(&mut store, &id, 2, "/Users/alice/secret").unwrap();
        usable_attempt(&mut store, &id, 3);
        advance_to_checking(&mut store, &id, 5).unwrap();
        record_evidence(&mut store, &mut rk(), &id, 6, &passing_input('c')).unwrap();
        let child = start_review(&mut store, &k, &id, 7, "fore").unwrap_err();
        assert_eq!(child.code, "child");
        // A review session that the kernel answers with a child's id fails.
        k.review_start = Some(Ok("c1".into()));
        start_review(&mut store, &k, &id, 7, "rev").unwrap();
        let run = sync_review(&mut store, &mut k, &id, 8).unwrap();
        let s = run.attempts.last().unwrap().session.clone().unwrap();
        assert_eq!(s.status, S::Failed);
        assert!(s.reason.unwrap().contains("delegated child"));
    }

    // S216-1: checked implementer attempts.

    fn checked_kernel(entries: Vec<String>) -> session::Fake {
        session::Fake {
            transcripts: vec![("s1".into(), entries)],
            ..session::Fake::claude(r#"{"state":"running","since":1}"#)
        }
    }

    fn entry(i: u64, kind: &str, body: serde_json::Value) -> String {
        serde_json::json!({"v": 1, "i": i, "kind": kind, "at": i, "body": body}).to_string()
    }

    fn checked_run(store: &mut Memory, k: &session::Fake) -> String {
        let id = settled_run(store);
        confirm_checkout(store, &id, 0, "/c").unwrap();
        start_checked_implementer(store, k, &id, 1, "impl").unwrap();
        id
    }

    #[test]
    fn s216_1_ac1_a_checked_attempt_waits_for_its_brief() {
        let mut store = Memory::default();
        let k = checked_kernel(vec![]);
        let id = checked_run(&mut store, &k);
        let run = run(&store, &id).unwrap();
        let a = &run.attempts[0];
        assert!(a.checked && a.role == "implementer" && run.state == State::Building);
        assert_eq!(a.judge, Judge::new());
        assert!(k.starts.is_empty());
        let words = reason(&run, None).unwrap();
        assert!(words.ends_with("Your judge is checking the brief."), "{words}");
        // The same refusals as an unchecked start.
        let other = settled_run(&mut store);
        assert_eq!(
            start_checked_implementer(&mut store, &k, &other, 0, "impl").unwrap_err().code,
            "no-checkout"
        );
        confirm_checkout(&mut store, &other, 0, "/c").unwrap();
        assert_eq!(
            start_checked_implementer(&mut store, &k, &other, 1, "nope").unwrap_err().code,
            "no-profile"
        );
    }

    #[test]
    fn s216_1_ac2_a_checked_run_has_no_unchecked_fallback() {
        let mut store = Memory::default();
        let mut k = checked_kernel(vec![]);
        let id = checked_run(&mut store, &k);
        sync_implementer(&mut store, &mut k, &id, 2).unwrap();
        k.turn(r#"{"state":"idle","stop":{"kind":"failed","error":"judge"}}"#);
        let run = sync_implementer(&mut store, &mut k, &id, 3).unwrap();
        assert_eq!(run.attempts[0].session.as_ref().unwrap().status, session::Status::Failed);
        let refused = start_implementer(&mut store, &k, &id, run.step, "impl").unwrap_err();
        assert_eq!(refused.code, "unchecked");
        assert!(refused.message.contains("no unchecked fallback"));
        assert_eq!(super::run(&store, &id).unwrap(), run);
        let again = start_checked_implementer(&mut store, &k, &id, run.step, "impl").unwrap();
        assert!(again.attempts[1].checked);
        // A checked attempt after an unchecked one is allowed.
        let other = settled_run(&mut store);
        confirm_checkout(&mut store, &other, 0, "/c").unwrap();
        let mut k2 = session::Fake::claude(session::DONE);
        start_implementer(&mut store, &k2, &other, 1, "impl").unwrap();
        sync_implementer(&mut store, &mut k2, &other, 2).unwrap();
        let run = start_checked_implementer(&mut store, &k2, &other, 3, "impl").unwrap();
        assert!(!run.attempts[0].checked && run.attempts[0].judge == Judge::default());
        assert!(run.attempts[1].checked);
    }

    #[test]
    fn s216_1_ac5_a_session_that_works_before_its_verdict_is_stopped_and_released() {
        let mut store = Memory::default();
        let mut k = checked_kernel(vec![entry(
            1,
            "message",
            serde_json::json!({"role": "agent", "content": [{"type": "text", "text": "Hi."}]}),
        )]);
        let id = checked_run(&mut store, &k);
        let run = sync_implementer(&mut store, &mut k, &id, 2).unwrap();
        let s = run.attempts[0].session.clone().unwrap();
        assert_eq!(s.status, session::Status::Failed);
        assert_eq!(s.reason.as_deref(), Some(checked::unchecked("s1").as_str()));
        assert_eq!(k.cancels, ["s1"]);
        assert_eq!(k.releases, ["st1"]);
        assert!(s.stream.is_none());
        assert!(reason(&run, None).unwrap().contains("there is no unchecked fallback"));
    }

    #[test]
    fn s216_1_ac6_ac7_verdicts_show_in_the_reason_and_are_no_review() {
        let mut store = Memory::default();
        let mut k = checked_kernel(vec![
            entry(1, "verdict", serde_json::json!({"on": "input", "outcome": "safe",
                "reasons": ["unsafe: 0.10"], "by": "checked"})),
            entry(2, "ask", serde_json::json!({"id": "a1", "kind": "check", "toolCallId": "t1",
                "toolCall": {"toolCallId": "t1", "title": "Edit"}})),
        ]);
        let id = checked_run(&mut store, &k);
        let run = sync_implementer(&mut store, &mut k, &id, 2).unwrap();
        assert!(reason(&run, None).unwrap().ends_with("Your judge is checking Edit."));
        k.transcripts[0].1.push(entry(3, "verdict", serde_json::json!({"on": "a1",
            "toolCallId": "t1", "outcome": "safe", "reasons": ["unsafe: 0.05"], "by": "checked"})));
        k.turn(session::DONE);
        let run = sync_implementer(&mut store, &mut k, &id, 3).unwrap();
        assert_eq!(run.state, State::Building);
        assert!(run.active_review.is_none() && review_of(&store, &run, 1).is_none());
        assert!(run.attempts[0].judge.checks.iter().all(|c| c.outcome == checked::Outcome::Safe));
        assert_eq!(
            reason(&run, None).as_deref(),
            Some("Attempt #1 is usable. Inspect the diff in /c, then advance to checking.")
        );
        let run = advance_to_checking(&mut store, &id, 4).unwrap();
        assert_eq!(run.state, State::Checking);
        assert_eq!(
            confirm_review(&mut store, &k, &id, 5, 1, &Review { verdict: Verdict::Approve,
                findings: vec![] }).unwrap_err().code,
            "wrong-state"
        );
        k.transcripts[0].1.push(entry(4, "verdict", serde_json::json!({"on": "a2",
            "outcome": "unsafe", "reasons": ["unsafe: 0.95"], "by": "checked"})));
        let blocked = Run { state: State::Building, ..run.clone() };
        let mut j = blocked.attempts[0].judge.clone();
        let mut s = blocked.attempts[0].session.clone().unwrap();
        checked::sync(&mut k, &mut j, &mut s);
        let mut blocked = blocked;
        blocked.attempts[0].judge = j;
        assert!(reason(&blocked, None).unwrap().ends_with(
            "Your judge found a2 unsafe: unsafe: 0.95. That action stays blocked; Foreman starts \
             no unchecked session."
        ));
    }

    /// #48: a root that ended with a child still counted live (here lost, the child listed under
    /// another profile, which keeps it live): stop-delegation cancels the child and clears it.
    #[test]
    fn s216_2_ac3_stop_clears_a_live_child_of_an_ended_root() {
        let mut store = Memory::default();
        let id = settled_run(&mut store);
        let mut k = dk();
        start_delegation(&mut store, &k, &id, 0, "rev", "fore", "Cut the briefs.").unwrap();
        sync_delegation(&mut store, &mut k, &id, 1).unwrap();
        k.sessions.retain(|s| s.id != "p1");
        k.session("c1").profile = "elevated".into();
        let run = sync_delegation(&mut store, &mut k, &id, 2).unwrap();
        assert_eq!(run.delegations[0].session.status, S::Lost);
        assert_eq!(run.delegations[0].live(), 1);
        let run = stop_delegation(&mut store, &mut k, &id, 3).unwrap();
        assert_eq!(k.cancels, ["c1"]);
        let c = &run.delegations[0].children[0];
        assert!(!c.live && c.status == S::Stopped && c.reason.as_deref() == Some("Stopped by Alice."));
        assert_eq!(run.delegations[0].live(), 0);
        assert_eq!(stop_delegation(&mut store, &mut k, &id, 4).unwrap_err().code, "no-session");
    }

    /// #51 (review S216 r1 P1.2): a lost root with two children counted live: one stop cancels
    /// both, in order, and clears each.
    #[test]
    fn s234_2_ac3_stop_clears_several_live_children_of_an_ended_root() {
        let mut store = Memory::default();
        let id = settled_run(&mut store);
        let mut k = dk();
        k.transcripts[0].1.push(
            r#"{"v":1,"i":3,"kind":"child","body":{"session":"c2","toolCallId":"k2"}}"#.into(),
        );
        k.sessions.push(session::SessionInfo {
            id: "c2".into(),
            profile: "fore".into(),
            backend: "openai".into(),
            workspace: None,
            turn: r#"{"state":"running","since":1}"#.into(),
        });
        start_delegation(&mut store, &k, &id, 0, "rev", "fore", "Cut the briefs.").unwrap();
        let run = sync_delegation(&mut store, &mut k, &id, 1).unwrap();
        assert_eq!(run.delegations[0].live(), 2);
        k.sessions.retain(|s| s.id != "p1");
        k.session("c1").profile = "elevated".into();
        let run = sync_delegation(&mut store, &mut k, &id, 2).unwrap();
        assert_eq!(run.delegations[0].session.status, S::Lost);
        assert_eq!(run.delegations[0].live(), 2);
        let run = stop_delegation(&mut store, &mut k, &id, 3).unwrap();
        assert_eq!(k.cancels, ["c1", "c2"]);
        for c in &run.delegations[0].children {
            assert!(!c.live && c.status == S::Stopped, "{c:?}");
            assert_eq!(c.reason.as_deref(), Some("Stopped by Alice."));
        }
        assert_eq!(run.delegations[0].live(), 0);
        assert_eq!(stop_delegation(&mut store, &mut k, &id, 4).unwrap_err().code, "no-session");
    }
}
