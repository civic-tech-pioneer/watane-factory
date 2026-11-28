# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

- [~] **JF1-1 · Plan and hand off** (watane step 6, the main line). In flight (cloud, builder claude, reviewer codex: the repository joined the Codex `watane` environment 2026-11-28; routine `trig_0115fFChXSGujUeQtnujmzEk` 07:35 UTC). Sketched 2026-11-28 by Deputy Paper on the human's JF1-ADOPT answer. r1 (Codex https://chatgpt.com/local/6b0a899e-5a40-83eb-9766-6fe08082d057): 1/1; answers 71cb708, CI green; r2 Codex review https://chatgpt.com/local/6b0a9721-1714-83ed-b13d-23c90310407f on GPT-6 Sol, 08:55 UTC (Deputy Scissors).
  Story: Alice installs the factory mod (slug `factory`) in watane and uses its two pages, Planning and Foreman, to dispatch one real slice's brief as a versioned snapshot, preview it, import it and find it again after a reload.
  First task: adopt the design. Copy watane `spec/design/factory/VISION.md`, `FUNCTIONAL.md` and `TECHNICAL.md` (at watane main) into `spec/` here with the spec-adopt skill, so the chain in config.toml exists; watane's copy becomes a pointer in a later watane slice, not this one.
  Outcomes (FUNCTIONAL JF1 outcome 1, TECHNICAL 1.1), each checked by a user-sim in the installed mod on watane-dev's real host:
  1. Planning shows project, plan revision, slice, base, branch, scope, acceptance and decisions; Alice dispatches and copies one snapshot (version 1, the fields and limits of TECHNICAL 1.1).
  2. Foreman previews a pasted snapshot with the same fields and imports it only on Alice's confirmation; a malformed, unsupported-version, duplicate- or unknown-key, or over-32-KiB input shows its problem and creates no run.
  3. After a reload the exported snapshot and the imported run are both still there; editing the Planning draft leaves the imported brief unchanged (immutable copy, its own run id).
  4. A snapshot with an open decision imports and shows what is open; the implementer start action is refused while any decision is open (the start itself is JF1-2's: here only the refusal and its words).
  Touches: the whole repository (new: `mod.toml` with `repository` naming this repo, the mod's source, its two pages, its tests, `spec/`). Interfaces: the snapshot format of TECHNICAL 1.1 (a format a person pastes: Door C, settled for JF1 by S150) and the mod's WIT world as watane-dev's template gives it; no new host interface, no agent session (JF1-2 needs harness F's profiles). Constraints: the pages fetch no Git data; no network grant; storage in the mod's own state. Protects: *core*. Size: a whole capability (a new mod with two pages). spec-check: run on the adopted files by the first task.


## Sketched

## Done

## Deputy decisions

## Human answers

- 2026-11-28 (to Deputy Paper, JF1-ADOPT): adopt this repository into the collection; the mod's slug is `factory`, signed with the human's own maker identity (as for the other watane-mods). On the human's request Deputy Paper added this repository to the Codex `watane` environment (2026-11-28).

## Waiting on the human

## Friction

## Suite time
