# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S173: JF1-2a, the run's evidence before a session exists (main line)

Sketched 2026-11-28 by Deputy Scissors. Builder claude, reviewer codex. Rule 3 says Codex (last two handed out: S172 codex, S170 claude), but the Codex `watane` environment has no Cargo or watane-dev for this repository (S167 r2, S171 r1), so a Codex build team could run neither the mod gate nor a user-sim; a Claude cloud runs the real host since S171. In flight (cloud, builder claude, routine `trig_01MNA7f2w2xsYKv64mFBcGKt`, 21:57 UTC). Delivered PR #16 at 53e0f18b, CI green; r1 Codex review https://chatgpt.com/local/6b0b553b-d8d8-83ed-862c-3e7a48a8b07e (GPT-6 Sol). spec-check 7fee225: spec-lint 0 errors (16 warnings: no item ids yet); J3 TECHNICAL 1.2 against FUNCTIONAL JF1 outcome 3 and against VISION Goals, J4 against TECHNICAL 6 row JF1-2: all ok.

Why now: JF1-2 waits on harness F (S170, S172) only for its session; the run, its checkout and Alice's evidence (TECHNICAL 1.2) do not. This builds that half so JF1-2b only wires the implementer session.

Story: from a run she imported (JF1-1), Alice confirms her dedicated checkout, moves the run to checking, records her PR, its head, diff and project checks, and sees each evidence revision she recorded, in the Foreman page, across reloads (FUNCTIONAL JF1 outcome 3; TECHNICAL 1.2's records PR observation and Check evidence, its run states Dispatched, Building, Checking and Abandoned).

Outcomes (user-sim on `watane-dev serve`):
1. Alice confirms an absolute checkout path for the run against its project, base and branch; it survives a reload and appears in neither an exported snapshot nor anything bound for a reviewer.
2. With the stand-in for the implementer (below), the run goes Dispatched, Building, Checking; there Alice records a PR observation: a repository or source branch other than the snapshot's, equal source and target branches, a number that is not positive or a short head is refused with the reason, and creates nothing.
3. Alice records the required checks with a result each; a missing result shows pending, a failed one keeps the run at checking with the reason visible, an explicitly empty set is allowed; she can return to building, after which her next observation is a new evidence revision even with the same head.
4. A changed head, diff or check set starts the next evidence revision and keeps the earlier bundle visible; re-entering the identical active bundle changes nothing; a stale page action (a second tab acting on an older revision) is refused and the latest record kept.
5. Alice abandons the run; it is terminal, with its evidence kept.

Touches: `logic/`, `ui/`, `tests/`, `spec/TECHNICAL.md` (1.2, only to record what the build settles), maybe `wit/` (no new import). Interfaces: the run's records are mod state on disk (a format: write it in TECHNICAL 1.2 as built); no new grant or import, no session call.

Constraints: no agent session and no harness call: the implementer attempt is a stand-in that only a test or dev build can drive (named so in the UI, absent from a release build), replaced in JF1-2b; Reviewing, Ready, Merged stay out (JF1-3). Keep JF1-1's snapshot rules and its two accepted limits as they are. The path is local run data (1.2). Protects: *core*. Boundary: TECHNICAL 4 lists the mod's grants; this slice adds none, so the adversary runs only if the diff touches a file section 4 names.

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
