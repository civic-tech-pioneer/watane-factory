//! The factory mod: the Planning and Foreman pages' calls over the mod's private state
//! (TECHNICAL 1.1, 1.2). This file only converts between the WIT records and the logic's types.
wit_bindgen::generate!({ path: "../wit", world: "factory", generate_all });

mod checked;
mod delegation;
mod evidence;
mod foreman;
mod planning;
mod session;
mod snapshot;
mod store;

use exports::mods::factory::foreman as wf;
use exports::mods::factory::planning as wp;
use mods::agent::sessions as ks;
use watane::host::state;

struct Mod;

/// The host's private state of this mod.
struct Host;

impl store::Store for Host {
    fn get(&self, key: &str) -> Option<Vec<u8>> {
        state::get(key)
    }
    fn put(&mut self, key: &str, value: &[u8]) {
        state::put(key, value)
    }
}

/// The agent kernel's `sessions`, as this mod (the owner of its sessions) calls it.
struct Agent;

fn kernel_error(e: ks::Error) -> session::KernelError {
    use ks::Error as E;
    use session::KernelError::Other;
    match e {
        E::UnknownSession => session::KernelError::UnknownSession,
        E::NotOwner => Other("not-owner".into()),
        E::Refused(list) => Other(format!(
            "refused ({})",
            list.iter()
                .map(|r| format!("{}: {}", r.field, r.reason))
                .collect::<Vec<_>>()
                .join("; ")
        )),
        E::QueueFull => Other("queue-full".into()),
        E::Quota => Other("quota".into()),
        E::Paused(until) => Other(format!("paused ({until})")),
        E::Backend(words) => Other(format!("backend ({words})")),
        E::UnknownInput => Other("unknown-input".into()),
        E::UnknownAllow => Other("unknown-allow".into()),
        E::Behind(through) => Other(format!("behind ({through})")),
        E::TooLarge(limit) => Other(format!("too-large ({limit})")),
        E::Busy => Other("busy".into()),
    }
}

impl session::Kernel for Agent {
    fn profiles(&self) -> Vec<session::ProfileInfo> {
        ks::profiles()
            .into_iter()
            .map(|p| session::ProfileInfo {
                name: p.name,
                backend: p.backend,
                model: p.model,
            })
            .collect()
    }
    fn check(&self, profile: &str, overlay: &str) -> Vec<session::Refusal> {
        ks::check(profile, overlay)
            .into_iter()
            .map(|r| session::Refusal {
                field: r.field,
                reason: r.reason,
            })
            .collect()
    }
    fn start(
        &mut self,
        key: &str,
        profile: &str,
        overlay: &str,
        input: &str,
    ) -> Result<String, session::KernelError> {
        ks::start(key, profile, overlay, input).map_err(kernel_error)
    }
    fn say(&mut self, id: &str, key: &str, input: &str) -> Result<u64, session::KernelError> {
        ks::say(id, key, input).map_err(kernel_error)
    }
    fn start_in_folder(
        &mut self,
        key: &str,
        profile: &str,
        overlay: &str,
        input: &str,
        folder: &str,
    ) -> Result<String, session::KernelError> {
        ks::start_in_folder(key, profile, overlay, input, folder).map_err(kernel_error)
    }
    /// Pages the owner-scoped list until the session or the list's end; at most 16 pages of 64.
    fn find(&self, id: &str) -> Result<Option<session::SessionInfo>, session::KernelError> {
        let mut after: Option<String> = None;
        for _ in 0..16 {
            let page = ks::list(after.as_deref(), 64).map_err(kernel_error)?;
            if let Some(s) = page.iter().find(|s| s.id == id) {
                return Ok(Some(session::SessionInfo {
                    id: s.id.clone(),
                    profile: s.profile.clone(),
                    backend: s.backend.clone(),
                    workspace: s.workspace.clone(),
                    turn: s.turn.clone(),
                }));
            }
            match page.last() {
                Some(last) if page.len() == 64 && after.as_deref() != Some(last.id.as_str()) => {
                    after = Some(last.id.clone())
                }
                _ => break,
            }
        }
        Ok(None)
    }
    fn read(&self, id: &str, after: u64, max: u32) -> Result<session::Page, session::KernelError> {
        ks::read(id, after, None, max)
            .map(|p| session::Page {
                entries: p.entries,
                last: p.last,
            })
            .map_err(kernel_error)
    }
    fn answer(
        &mut self,
        id: &str,
        key: &str,
        ask: &str,
        decision: &str,
    ) -> Result<(), session::KernelError> {
        ks::answer(id, key, ask, decision).map_err(kernel_error)
    }
    fn interrupt(&mut self, id: &str) -> Result<(), session::KernelError> {
        ks::interrupt(id, None).map_err(kernel_error)
    }
    fn cancel(&mut self, id: &str) {
        ks::cancel(id)
    }
    fn attach(&mut self, id: &str, after: u64) -> Result<String, session::KernelError> {
        match ks::attach(id, after, "{}") {
            Err(ks::Error::Behind(through)) if through > after => {
                ks::attach(id, through, "{}").map_err(kernel_error)
            }
            other => other.map_err(kernel_error),
        }
    }
    fn release(&mut self, stream: &str) {
        watane::host::streams::cancel(stream)
    }
}

/// The owner streams the foreman holds: each item is taken and dropped, since the page reads the
/// transcript by index; an ended stream is marked for the next sync to attach again.
impl exports::watane::host::stream_sink::Guest for Mod {
    fn items(_s: String, _items: Vec<watane::host::streams::Item>) -> watane::host::streams::SinkOutcome {
        watane::host::streams::SinkOutcome::Taken
    }
    fn ended(s: String, _outcome: watane::host::streams::Outcome) {
        if !s.is_empty() && s.len() <= session::ID_LIMIT {
            state::put(&foreman::ended_key(&s), b"1");
        }
    }
}

impl wp::Guest for Mod {
    fn draft() -> wp::Snapshot {
        to_wit(planning::draft(&Host))
    }

    fn save_draft(draft: wp::Snapshot) {
        planning::save_draft(&mut Host, &from_wit(draft))
    }

    fn dispatch() -> Result<wp::DispatchedSnapshot, wp::Problem> {
        planning::dispatch(&mut Host)
            .map(dispatch_to_wit)
            .map_err(problem)
    }

    fn dispatches() -> Vec<wp::DispatchedSnapshot> {
        planning::dispatches(&Host)
            .into_iter()
            .map(dispatch_to_wit)
            .collect()
    }

    fn record_result(number: u32, run: String) -> Result<wp::DispatchedSnapshot, wp::Problem> {
        planning::record_result(&mut Host, number, &run)
            .map(dispatch_to_wit)
            .map_err(problem)
    }
}

impl wf::Guest for Mod {
    fn preview(text: String) -> Result<wp::Snapshot, wp::Problem> {
        foreman::preview(&text).map(to_wit).map_err(problem)
    }

    fn import(text: String) -> Result<wf::Run, wp::Problem> {
        foreman::import(&mut Host, &text)
            .map(run_to_wit)
            .map_err(problem)
    }

    fn runs() -> Vec<wf::Run> {
        foreman::runs(&Host).into_iter().map(run_to_wit).collect()
    }

    fn implementer_profiles() -> Vec<wf::Profile> {
        foreman::implementer_profiles(&Agent)
            .into_iter()
            .map(|p| wf::Profile {
                name: p.name,
                model: p.model,
            })
            .collect()
    }

    fn start_implementer(id: String, step: u32, profile: String) -> Result<wf::Run, wp::Problem> {
        answer(foreman::start_implementer(&mut Host, &Agent, &id, step, &profile))
    }

    fn start_checked_implementer(
        id: String,
        step: u32,
        profile: String,
    ) -> Result<wf::Run, wp::Problem> {
        answer(foreman::start_checked_implementer(
            &mut Host, &Agent, &id, step, &profile,
        ))
    }

    fn sync_implementer(id: String, step: u32) -> Result<wf::Run, wp::Problem> {
        answer(foreman::sync_implementer(&mut Host, &mut Agent, &id, step))
    }

    fn transcript(id: String, attempt: u32, after: u64) -> Result<wf::TranscriptPage, wp::Problem> {
        foreman::transcript(&Host, &Agent, &id, attempt, after)
            .map(|p| wf::TranscriptPage {
                entries: p.entries,
                last: p.last,
            })
            .map_err(problem)
    }

    fn answer_ask(
        id: String,
        step: u32,
        attempt: u32,
        ask: String,
        allow: bool,
    ) -> Result<wf::Run, wp::Problem> {
        answer(foreman::answer_ask(&mut Host, &mut Agent, &id, step, attempt, &ask, allow))
    }

    fn interrupt_implementer(id: String, step: u32) -> Result<wf::Run, wp::Problem> {
        answer(foreman::interrupt_implementer(&mut Host, &mut Agent, &id, step))
    }

    fn stop_implementer(id: String, step: u32) -> Result<wf::Run, wp::Problem> {
        answer(foreman::stop_implementer(&mut Host, &mut Agent, &id, step))
    }

    fn confirm_checkout(id: String, step: u32, path: String) -> Result<wf::Run, wp::Problem> {
        answer(foreman::confirm_checkout(&mut Host, &id, step, &path))
    }

    fn advance_to_checking(id: String, step: u32) -> Result<wf::Run, wp::Problem> {
        answer(foreman::advance_to_checking(&mut Host, &id, step))
    }

    fn return_to_building(id: String, step: u32) -> Result<wf::Run, wp::Problem> {
        answer(foreman::return_to_building(&mut Host, &id, step))
    }

    fn abandon(id: String, step: u32) -> Result<wf::Run, wp::Problem> {
        answer(foreman::abandon(&mut Host, &id, step))
    }

    fn reviewer_profiles() -> Vec<wf::Profile> {
        foreman::reviewer_profiles(&Agent)
            .into_iter()
            .map(|p| wf::Profile {
                name: p.name,
                model: p.model,
            })
            .collect()
    }

    fn start_review(id: String, step: u32, profile: String) -> Result<wf::Run, wp::Problem> {
        answer(foreman::start_review(&mut Host, &Agent, &id, step, &profile))
    }

    fn sync_review(id: String, step: u32) -> Result<wf::Run, wp::Problem> {
        answer(foreman::sync_review(&mut Host, &mut Agent, &id, step))
    }

    fn review_input(id: String, attempt: u32) -> Result<String, wp::Problem> {
        foreman::review_input(&Host, &id, attempt).map_err(problem)
    }

    fn add_excerpt(
        id: String,
        step: u32,
        attempt: u32,
        head: String,
        text: String,
    ) -> Result<wf::Run, wp::Problem> {
        answer(foreman::add_excerpt(&mut Host, &id, step, attempt, &head, &text))
    }

    fn stop_review(id: String, step: u32) -> Result<wf::Run, wp::Problem> {
        answer(foreman::stop_review(&mut Host, &mut Agent, &id, step))
    }

    fn confirm_review(
        id: String,
        step: u32,
        attempt: u32,
        review: wf::Review,
    ) -> Result<wf::Run, wp::Problem> {
        let review = evidence::Review {
            verdict: match review.verdict {
                wf::Verdict::Approve => evidence::Verdict::Approve,
                wf::Verdict::RequestChanges => evidence::Verdict::RequestChanges,
            },
            findings: review
                .findings
                .into_iter()
                .map(|f| evidence::Finding {
                    location: f.location,
                    reason: f.reason,
                })
                .collect(),
        };
        answer(foreman::confirm_review(&mut Host, &Agent, &id, step, attempt, &review))
    }

    fn planning_profiles() -> Vec<wf::Profile> {
        foreman::planning_profiles(&Agent)
            .into_iter()
            .map(|p| wf::Profile {
                name: p.name,
                model: p.model,
            })
            .collect()
    }

    fn start_delegation(
        id: String,
        step: u32,
        profile: String,
        child_profile: String,
        round: String,
    ) -> Result<wf::Run, wp::Problem> {
        answer(foreman::start_delegation(
            &mut Host,
            &Agent,
            &id,
            step,
            &profile,
            &child_profile,
            &round,
        ))
    }

    fn sync_delegation(id: String, step: u32) -> Result<wf::Run, wp::Problem> {
        answer(foreman::sync_delegation(&mut Host, &mut Agent, &id, step))
    }

    fn stop_delegation(id: String, step: u32) -> Result<wf::Run, wp::Problem> {
        answer(foreman::stop_delegation(&mut Host, &mut Agent, &id, step))
    }

    fn delegation_transcript(
        id: String,
        delegation: u32,
        session: String,
        after: u64,
    ) -> Result<wf::TranscriptPage, wp::Problem> {
        foreman::delegation_transcript(&Host, &Agent, &id, delegation, &session, after)
            .map(|p| wf::TranscriptPage {
                entries: p.entries,
                last: p.last,
            })
            .map_err(problem)
    }

    fn record_merge(id: String, step: u32, receipt: wp::MergeReceipt) -> Result<wf::Run, wp::Problem> {
        let receipt = evidence::Receipt {
            repository: receipt.repository,
            number: receipt.number,
            approved_head: receipt.approved_head,
            merge_commit: receipt.merge_commit,
            observed_at: receipt.observed_at,
        };
        answer(foreman::record_merge(&mut Host, &id, step, &receipt))
    }

    fn record_evidence(
        id: String,
        step: u32,
        evidence: wf::EvidenceInput,
    ) -> Result<wf::Run, wp::Problem> {
        let o = evidence.observation;
        let input = evidence::Input {
            observation: evidence::Observation {
                repository: o.repository,
                number: o.number,
                target: o.target,
                source_repository: o.source_repository,
                source: o.source,
                head: o.head,
                observed_at: o.observed_at,
            },
            diff: evidence.diff,
            checks: evidence
                .checks
                .into_iter()
                .map(|c| evidence::Check {
                    name: c.name,
                    outcome: c.outcome.map(|o| match o {
                        wf::Outcome::Pass => evidence::Outcome::Pass,
                        wf::Outcome::Fail => evidence::Outcome::Fail,
                    }),
                    reference: c.reference,
                    summary: c.summary,
                })
                .collect(),
            no_required_checks: evidence.no_required_checks,
        };
        answer(foreman::record_evidence(&mut Host, &mut Agent, &id, step, &input))
    }
}

fn answer(r: Result<foreman::Run, snapshot::Problem>) -> Result<wf::Run, wp::Problem> {
    r.map(run_to_wit).map_err(problem)
}

export!(Mod);

fn to_wit(s: snapshot::Snapshot) -> wp::Snapshot {
    wp::Snapshot {
        version: s.version,
        project: s.project,
        slice: s.slice,
        plan_revision: s.plan_revision,
        base: s.base,
        branch: s.branch,
        scope: s.scope,
        acceptance: s.acceptance,
        decisions: s
            .decisions
            .into_iter()
            .map(|d| wp::Decision {
                status: match d.status {
                    snapshot::DecisionStatus::Settled => wp::DecisionStatus::Settled,
                    snapshot::DecisionStatus::Open => wp::DecisionStatus::Open,
                },
                text: d.text,
            })
            .collect(),
    }
}

fn from_wit(s: wp::Snapshot) -> snapshot::Snapshot {
    snapshot::Snapshot {
        version: s.version,
        project: s.project,
        slice: s.slice,
        plan_revision: s.plan_revision,
        base: s.base,
        branch: s.branch,
        scope: s.scope,
        acceptance: s.acceptance,
        decisions: s
            .decisions
            .into_iter()
            .map(|d| snapshot::Decision {
                status: match d.status {
                    wp::DecisionStatus::Settled => snapshot::DecisionStatus::Settled,
                    wp::DecisionStatus::Open => snapshot::DecisionStatus::Open,
                },
                text: d.text,
            })
            .collect(),
    }
}

fn problem(p: snapshot::Problem) -> wp::Problem {
    wp::Problem {
        code: p.code,
        message: p.message,
    }
}

fn dispatch_to_wit(d: planning::Dispatch) -> wp::DispatchedSnapshot {
    wp::DispatchedSnapshot {
        number: d.number,
        text: d.text,
        result: d.result.map(|r| wp::SliceResult {
            run: r.run,
            receipt: receipt_to_wit(r.receipt),
        }),
    }
}

fn receipt_to_wit(r: evidence::Receipt) -> wp::MergeReceipt {
    wp::MergeReceipt {
        repository: r.repository,
        number: r.number,
        approved_head: r.approved_head,
        merge_commit: r.merge_commit,
        observed_at: r.observed_at,
    }
}

/// A run with its evidence revisions, read from the host's state.
fn run_to_wit(r: foreman::Run) -> wf::Run {
    let evidence = foreman::evidence_of(&Host, &r);
    let active = evidence
        .iter()
        .find(|e| Some(e.revision) == r.active_evidence);
    let reason = foreman::reason(&r, active);
    let reviews: Vec<_> = r
        .attempts
        .iter()
        .map(|a| foreman::review_of(&Host, &r, a.number))
        .collect();
    wf::Run {
        id: r.id,
        state: match r.state {
            foreman::State::Dispatched => wf::RunState::Dispatched,
            foreman::State::Building => wf::RunState::Building,
            foreman::State::Checking => wf::RunState::Checking,
            foreman::State::Reviewing => wf::RunState::Reviewing,
            foreman::State::Ready => wf::RunState::Ready,
            foreman::State::Merged => wf::RunState::Merged,
            foreman::State::Abandoned => wf::RunState::Abandoned,
        },
        snapshot: to_wit(r.snapshot),
        text: r.text,
        step: r.step,
        checkout: r.checkout,
        attempts: r
            .attempts
            .into_iter()
            .zip(reviews)
            .map(|(a, review)| wf::Attempt {
                number: a.number,
                role: a.role,
                backend: a.backend,
                evidence: a.evidence,
                review: review.map(review_to_wit),
                session: a.session.map(session_to_wit),
                excerpts: a
                    .excerpts
                    .into_iter()
                    .map(|e| wf::Excerpt {
                        head: e.head,
                        text: e.text,
                        sent: e.sent,
                    })
                    .collect(),
                checked: a.checked,
                checks: a.judge.checks.into_iter().map(check_to_wit).collect(),
            })
            .collect(),
        active_attempt: r.active_attempt,
        evidence: evidence.into_iter().map(evidence_to_wit).collect(),
        active_evidence: r.active_evidence,
        active_review: r.active_review,
        merge: r.merge.map(receipt_to_wit),
        reason,
        delegations: r.delegations.into_iter().map(delegation_to_wit).collect(),
    }
}

fn check_to_wit(c: checked::Check) -> wf::ToolCheck {
    wf::ToolCheck {
        on: c.on,
        kind: c.kind,
        call: c.call,
        tool: c.tool,
        index: c.index,
        outcome: match c.outcome {
            checked::Outcome::Checking => wf::JudgeOutcome::Checking,
            checked::Outcome::Safe => wf::JudgeOutcome::Safe,
            checked::Outcome::Unsafe => wf::JudgeOutcome::Unsafe,
            checked::Outcome::Unsure => wf::JudgeOutcome::Unsure,
        },
        reasons: c.reasons,
        decision: c.decision,
        decided_by: c.decided_by,
    }
}

fn delegation_to_wit(d: delegation::Delegation) -> wf::Delegation {
    let live = d.live();
    wf::Delegation {
        number: d.number,
        child_profile: d.child_profile,
        round: d.round,
        session: session_to_wit(d.session),
        children: d
            .children
            .into_iter()
            .map(|c| wf::ChildSession {
                session: c.session,
                call: c.call,
                index: c.index,
                profile: c.profile,
                status: status_to_wit(c.status),
                live: c.live,
                seconds: c.seconds,
                tools: c.tools,
                tokens: c.tokens,
                result: c.result,
                reason: c.reason,
            })
            .collect(),
        refusals: d
            .refusals
            .into_iter()
            .map(|r| wf::TaskRefusal {
                call: r.call,
                index: r.index,
                code: r.code,
                refusals: r.refusals,
            })
            .collect(),
        live,
        total: d.total,
    }
}

fn status_to_wit(s: session::Status) -> wf::SessionStatus {
    use session::Status as S;
    match s {
        S::Starting => wf::SessionStatus::Starting,
        S::Running => wf::SessionStatus::Running,
        S::Waiting => wf::SessionStatus::Waiting,
        S::Usable => wf::SessionStatus::Usable,
        S::Stopped => wf::SessionStatus::Stopped,
        S::Failed => wf::SessionStatus::Failed,
        S::Lost => wf::SessionStatus::Lost,
    }
}

fn session_to_wit(s: session::Session) -> wf::SessionAttempt {
    wf::SessionAttempt {
        profile: s.profile,
        key: s.key,
        id: s.id,
        backend: s.backend,
        cursor: s.cursor,
        status: status_to_wit(s.status),
        asks: s.asks,
        reason: s.reason,
    }
}

fn review_to_wit(r: evidence::Review) -> wf::Review {
    wf::Review {
        verdict: match r.verdict {
            evidence::Verdict::Approve => wf::Verdict::Approve,
            evidence::Verdict::RequestChanges => wf::Verdict::RequestChanges,
        },
        findings: r
            .findings
            .into_iter()
            .map(|f| wf::Finding {
                location: f.location,
                reason: f.reason,
            })
            .collect(),
    }
}

fn evidence_to_wit(e: evidence::Evidence) -> wf::Evidence {
    let status = match e.status() {
        evidence::Status::Passing => wf::ChecksStatus::Passing,
        evidence::Status::Failing => wf::ChecksStatus::Failing,
        evidence::Status::Pending => wf::ChecksStatus::Pending,
    };
    let o = e.observation;
    wf::Evidence {
        revision: e.revision,
        observation: wf::PrObservation {
            repository: o.repository,
            number: o.number,
            target: o.target,
            source_repository: o.source_repository,
            source: o.source,
            head: o.head,
            observed_at: o.observed_at,
        },
        diff: e.diff,
        checks: e
            .checks
            .into_iter()
            .map(|c| wf::Check {
                name: c.name,
                outcome: c.outcome.map(|o| match o {
                    evidence::Outcome::Pass => wf::Outcome::Pass,
                    evidence::Outcome::Fail => wf::Outcome::Fail,
                }),
                reference: c.reference,
                summary: c.summary,
            })
            .collect(),
        status,
    }
}
