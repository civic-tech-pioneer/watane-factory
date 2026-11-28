//! The factory mod: the Planning and Foreman pages' calls over the mod's private state
//! (TECHNICAL 1.1, 1.2). This file only converts between the WIT records and the logic's types.
wit_bindgen::generate!({ path: "../wit", world: "factory", generate_all });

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
    }
}

fn run_to_wit(r: foreman::Run) -> wf::Run {
    let reason = foreman::reason(&r);
    wf::Run {
        id: r.id,
        state: match r.state {
            foreman::State::Dispatched => wf::RunState::Dispatched,
            foreman::State::Building => wf::RunState::Building,
            foreman::State::Checking => wf::RunState::Checking,
            foreman::State::Abandoned => wf::RunState::Abandoned,
        },
        snapshot: to_wit(r.snapshot),
        text: r.text,
        step: r.step,
        checkout: r.checkout,
        attempts: r
            .attempts
            .into_iter()
            .map(|a| wf::Attempt {
                number: a.number,
                role: a.role,
                backend: a.backend,
            })
            .collect(),
        active_attempt: r.active_attempt,
        reason,
    }
}
