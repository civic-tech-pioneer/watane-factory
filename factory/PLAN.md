# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S174: JF1-3a, review evidence, readiness and the merge receipt before a session exists (main line)

Sketched 2026-11-29 by Deputy Scissors. Builder claude, reviewer codex: rule 3 says Codex (last two handed out: S173 claude, S172 codex), but the Codex `watane` environment still has no Cargo or watane-dev for this repository (S173's reason). In flight (cloud, builder claude, routine `trig_01KUwMYc7VNTK8PpH3k6ftad`, 23:04 UTC). Delivered PR #22 at 02fc6c24, CI green; r1 Codex review https://chatgpt.com/local/6b0b6485-9390-83eb-a825-a4a8d3cdc04b (GPT-6 Sol). spec-check b68faa7: J3 TECHNICAL 1.2 against FUNCTIONAL JF1 outcomes 4 and 5: ok (S173's run on 1.2 against VISION and 6 stands).

Why now: JF1-3 waits on harness F only for the OpenAI review session; recording a review, readiness and Alice's merge do not. With S173 this completes the run record, so JF1-2b and JF1-3b only wire sessions.

Story: from a run at checking with passing evidence (S173), Alice records a review of that exact evidence, confirms its verdict and findings, sees the run ready for her only when checks pass and the latest review attempt approves, and records her merge receipt; the run ends merged and Planning can show it done with its receipt (FUNCTIONAL JF1 outcomes 4 and 5; TECHNICAL 1.2's records Review evidence and Merge receipt, run states Reviewing, Ready for Alice, Merged).

Outcomes (user-sim on `watane-dev serve`):
1. With the stand-in reviewer (below), Alice starts a review on the current evidence revision; Foreman shows that revision, its head and the reviewing vendor; she enters the verdict and findings (each with a location or whole-slice scope and a reason) and confirms them.
2. A confirmed request for changes returns the run to building and clears readiness; the next observation is a new evidence revision, and the earlier verdict stays visible at its own revision.
3. Ready for Alice shows only with passing checks and a confirmed approval from the latest attempt on the current revision; a changed observation goes back to checking, and a fresh review removes readiness while it runs; a stale response or page action cannot restore readiness.
4. Alice records the merge receipt: same repository and PR, the approved head and the merge commit as separate fields; a different head or PR is refused. The run is merged and terminal.
5. In Planning she selects that run and records the result; the slice shows done with its receipt, across a reload.

Touches: `logic/`, `ui/`, `tests/`, `spec/TECHNICAL.md` (1.2, only to record what the build settles). Interfaces: the run's records on disk (extend S173's format, written in 1.2); no new grant or import, no session call.

Constraints: no agent session and no harness call: the review attempt is a stand-in only a test or dev build can drive, as S173's implementer, replaced in JF1-3b. Merging stays in Alice's repository tools: Foreman records, it never merges. Fold in #18 and #19 (S173's polish and its two accepted limits). Protects: *core*. Boundary: none added; the adversary runs if the diff touches a file TECHNICAL 4 names.

## Sketched

## Done

## Deputy decisions

- 2026-11-28 (Deputy Scissors): JF1-1 merged with user-sim `not run (environment)`: neither cloud can run watane's real host (#7); the builder's Chromium checks of all four outcomes on `watane-dev serve`, the reviewer's validators and adversary HELD, and CI's macOS gate stand in. Clause: deputy skill 6.1 (outcomes checked on the real programs). Undo: a user-sim run of JF1-1 once a cloud can run the host (#7).

## Human answers

- 2026-11-28 (to Deputy Paper, JF1-ADOPT): adopt this repository into the collection; the mod's slug is `factory`, signed with the human's own maker identity (as for the other watane-mods). On the human's request Deputy Paper added this repository to the Codex `watane` environment (2026-11-28).

## Waiting on the human

## Friction

- (JF1-1, acted on by S171: a Claude cloud now runs the real host; the Codex environment still lacks watane-dev, an account setting) watane v0.1.0 needs an IPv6 loopback, which the Claude cloud lacks; `cloud-setup.sh` installs neither the `watane` host nor the crate allowlist; the `spec-adopt` skill was missing in the cloud; the foreman built all four tasks itself (0 implementer runs). Evidence: #7.

## Suite time
