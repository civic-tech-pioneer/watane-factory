//! The factory mod: the Planning and Foreman pages' calls over the mod's private state
//! (TECHNICAL 1.1, 1.2). This file only converts between the WIT records and the logic's types.
wit_bindgen::generate!({ path: "../wit", world: "factory", generate_all });

mod evidence;
mod foreman;
mod planning;
mod snapshot;
mod store;

use exports::mods::factory::foreman as wf;
use exports::mods::factory::planning as wp;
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

    fn start_implementer(id: String) -> Result<(), wp::Problem> {
        foreman::start_implementer(&Host, &id).map_err(problem)
    }

    fn confirm_checkout(id: String, step: u32, path: String) -> Result<wf::Run, wp::Problem> {
        answer(foreman::confirm_checkout(&mut Host, &id, step, &path))
    }

    fn stand_in_attempt(id: String, step: u32) -> Result<wf::Run, wp::Problem> {
        answer(foreman::stand_in_attempt(&mut Host, &id, step))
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

    fn stand_in_review(id: String, step: u32) -> Result<wf::Run, wp::Problem> {
        answer(foreman::stand_in_review(&mut Host, &id, step))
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
        answer(foreman::confirm_review(&mut Host, &id, step, attempt, &review))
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
        answer(foreman::record_evidence(&mut Host, &id, step, &input))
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
            })
            .collect(),
        active_attempt: r.active_attempt,
        evidence: evidence.into_iter().map(evidence_to_wit).collect(),
        active_evidence: r.active_evidence,
        active_review: r.active_review,
        merge: r.merge.map(receipt_to_wit),
        reason,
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
