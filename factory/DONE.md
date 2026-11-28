# Done

- [x] **JF1-1 · Plan and hand off** (watane step 6, the main line). In flight (cloud, builder claude, reviewer codex: the repository joined the Codex `watane` environment 2026-11-28; routine `trig_0115fFChXSGujUeQtnujmzEk` 07:35 UTC). Sketched 2026-11-28 by Deputy Paper on the human's JF1-ADOPT answer. r1 (Codex https://chatgpt.com/local/6b0a899e-5a40-83eb-9766-6fe08082d057): 1/1; answers 71cb708, CI green; r2 Codex review https://chatgpt.com/local/6b0a9721-1714-83ed-b13d-23c90310407f on GPT-6 Sol, 08:55 UTC (Deputy Scissors).
  Story: Alice installs the factory mod (slug `factory`) in watane and uses its two pages, Planning and Foreman, to dispatch one real slice's brief as a versioned snapshot, preview it, import it and find it again after a reload.
  First task: adopt the design. Copy watane `spec/design/factory/VISION.md`, `FUNCTIONAL.md` and `TECHNICAL.md` (at watane main) into `spec/` here with the spec-adopt skill, so the chain in config.toml exists; watane's copy becomes a pointer in a later watane slice, not this one.
  Outcomes (FUNCTIONAL JF1 outcome 1, TECHNICAL 1.1), each checked by a user-sim in the installed mod on watane-dev's real host:
  1. Planning shows project, plan revision, slice, base, branch, scope, acceptance and decisions; Alice dispatches and copies one snapshot (version 1, the fields and limits of TECHNICAL 1.1).
  2. Foreman previews a pasted snapshot with the same fields and imports it only on Alice's confirmation; a malformed, unsupported-version, duplicate- or unknown-key, or over-32-KiB input shows its problem and creates no run.
  3. After a reload the exported snapshot and the imported run are both still there; editing the Planning draft leaves the imported brief unchanged (immutable copy, its own run id).
  4. A snapshot with an open decision imports and shows what is open; the implementer start action is refused while any decision is open (the start itself is JF1-2's: here only the refusal and its words).
  Touches: the whole repository (new: `mod.toml` with `repository` naming this repo, the mod's source, its two pages, its tests, `spec/`). Interfaces: the snapshot format of TECHNICAL 1.1 (a format a person pastes: Door C, settled for JF1 by S150) and the mod's WIT world as watane-dev's template gives it; no new host interface, no agent session (JF1-2 needs harness F's profiles). Constraints: the pages fetch no Git data; no network grant; storage in the mod's own state. Protects: *core*. Size: a whole capability (a new mod with two pages). spec-check: run on the adopted files by the first task.

  Merged 2026-11-28 ~09:15 UTC by Deputy Scissors (PR #4, rebase). Digest: Alice can install the factory mod, dispatch a slice as a versioned snapshot in Planning, preview and import it in Foreman, and find both again after a reload. Builder claude, reviewer codex (GPT-6 Sol); rounds r1 1/1, r2 0/0. Suite: `watane-dev test` 5 s warm, ~25 s cold. In flight ~1 h 40 min. Accepted limits: #6.


### S171: a cloud team runs the real watane host (upkeep, guard)

Sketched 2026-11-28 by Deputy Paper. Builder claude, against rule 3's count (Codex's turn): the outcome is a run in the Claude cloud, which only a Claude team can check; reviewer codex. In flight (cloud, builder claude, routine `trig_014ffszc14jdhJs1c562iWj9`, 19:36 UTC). Delivered PR #11, CI green, its user-sim ACCEPTED JF1-1 on the real host (#7); r1 Codex review https://chatgpt.com/local/6b0b49b4-75b4-83ed-b54e-2c06c3b6804c 21:40 UTC. Smaller than the size rule: it unblocks the user-sim of every slice of this repository (evidence #7).

Issues: #7, #6. Outcomes: `.claude/factory/cloud-setup.sh` installs `watane-dev` and the `watane` host from a watane commit at or after S101 (00cd4872, the IPv4-only fallback; v0.1.0 predates it) and the crate allowlist; in the Claude cloud, a user-sim of JF1-1's four outcomes runs on the real host and its result is posted on #7 (which closes on success, or gets the next step); #6's two lines land in TECHNICAL 1.1; CI green.

Touches: `.claude/factory/`, `spec/` (1.1 only), `factory/`. Constraints: no change to watane itself (a watane fix it needs becomes a watane issue, and the outcome names it); the Codex environment's setup is an account setting, not this slice's (say what it would need in #7). Protects: *guard*.

Merged 2026-11-28 ~21:55 UTC by Deputy Paper (PR #11, rebase). Digest: a Claude cloud team of this repository starts with watane-dev, the watane host and the crate allowlist, and runs its user-sim on the real host (JF1-1 ACCEPTED, #7). Builder claude, reviewer codex, 1 round (0/0). ~2.3 h in flight.
