# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S208: After JF1 item 2, Alice's planning session delegates a bounded round to a foreman child (main line, experiment)

Sketched 2026-11-30 by Deputy Paper. **Experiment: building ahead of a human gate.** The human, through the sync session (2026-11-30): "Let's try and see how well it works". The JF1-3 Mac run with Alice's OpenAI sign-in has not happened yet (Waiting on the human); this slice is built on dev's fakes, as S186 (JF1-3b) was, so that nothing is rebuilt when that run lands. Report at merge: what the fakes covered, what only the Mac run can show, and whether anything had to change after it. Builder claude by rule 3 (last two handed out: agentic-harness S207 codex, watane S206 codex) and rule 4 (the Codex environment has no watane-dev for this repository); reviewer codex. Gate scan: the judge is Jev (Human answers); no other human gate for this slice; the Mac run stays under Waiting on the human.

Why now: JF1 runs end to end on the fakes (S186). TECHNICAL 6 "After JF1" item 2 is the next step that needs no human answer: agentic-harness F's delegation and counters exist since its S134 (kernel 9.7).

Story: Alice's planning session runs as an authorized OpenAI root session. For one bounded piece of work inside its role it delegates to a foreman child under a named OpenAI child profile on the same model that passes the profile comparison (TECHNICAL 5, planning and foreman split row; agentic-harness 9.7). Foreman shows the child, its limits and its counters; the child's work comes back to the parent; the independent review stays a separately selected top-level role on the other vendor.

Outcomes (user-sim on `watane-dev serve` with dev's fakes; the real-host run is the Mac's):
1. From a planning session, Alice sees a child started under the named child profile, with its live and total counters and the parent's limits.
2. A child whose profile fails the comparison, or one past a limit, is refused with step, reason and last evidence; the parent keeps running.
3. The child's result returns to the parent; the run's evidence names which session did which part.
4. The review stays a top-level session on the other vendor; a child can never be selected as the reviewer.
5. The cloud's last task names, in the PR, the Mac run that remains and what it must show; nothing in the slice assumes a fake-only behaviour.

Touches: `logic/`, `ui/`, `tests/`, `spec/TECHNICAL.md` (6, "After JF1" item 2, only to record what was built). Interfaces: a client of agentic-harness `mods:agent@0.1.0/sessions` and 9.7 exactly as its TECHNICAL writes them, and of watane `agent-access` as host 19 writes it; a needed change goes back as `BLOCKED`, never a local workaround. Constraints: no new grant beyond TECHNICAL 4, else `BLOCKED`; no separate `access/<identity>` entry for the child; no unattended dispatch (it needs its own scope and consent); one checkout prepared by Alice (no worktree workspace). Protects: *core*. Boundary: TECHNICAL 4 (the mod's authority) and agentic-harness 14 ("A child cannot widen its owner's authority"): the adversary runs.

## Done

## Deputy decisions

- 2026-11-29 (Deputy Rock, rung 1): JF1-2b needs no shell path. The factory starts its implementer under the Claude profile Alice authorized; with the host's shell run stubbed (watane host TECHNICAL 19.3, Q39/Q42) and V27 undecided, that is a file-tools profile today, which edits but cannot run tests. Clause: TECHNICAL 6 row JF1-2 ("use the implementer path actually authorized") and 5 row N5 (file-tools-only "could use the current claude-code provider without waiting"). Undo: require a shell profile in Foreman once the shell path lands.

- 2026-11-28 (Deputy Scissors): JF1-1 merged with user-sim `not run (environment)`: neither cloud can run watane's real host (#7); the builder's Chromium checks of all four outcomes on `watane-dev serve`, the reviewer's validators and adversary HELD, and CI's macOS gate stand in. Clause: deputy skill 6.1 (outcomes checked on the real programs). Undo: a user-sim run of JF1-1 once a cloud can run the host (#7).

## Human answers

- 2026-11-25, the human (to deputy-5), repeated 2026-11-30 ("I already told this. Please prevent this from popping up again"): **the judge is Jev.** Its key is `TYPESAFE_API_KEY` on the Mac only (never read into a context or log, never a GitHub or cloud secret); spending limits are set at Jev. Every check against the real judge is a deputy probe on the Mac; cloud teams use the scripted judge. Source: agentic-harness PLAN, Human answers. Never ask again.

- 2026-11-30 (in the human's sync session): **the guarded-merge project for JF1-3 is a new scratch repository**, https://github.com/civic-tech-pioneer/factory-sandbox (public). Its ruleset on `main` (id 28372859, no bypass): changes by pull request only (0 approvals required, since Alice authors and merges; stale reviews dismissed on push), the Actions job `check` must pass on a head up to date with `main` (strict), no force push, no deletion. A direct push to `main` was refused (GH013). The head guard of the merge itself is Foreman's (merge only at the reviewed head). Undo: delete the repository.

- 2026-11-29 (to Deputy Rock): **V7 sequencing for JF1-3: (a)**. A supervised first cut on GitHub evidence precedes the V7 statements: Alice carries PR, head, checks and review by hand, her merge is a local receipt bound to the head; signed statements (slice intent, verdict at a head, merge decision, release) come in a later slice. JF1-3b writes this into TECHNICAL 5 row "V7 statements and sequencing" with spec-change. Undo: a migration of local receipts to statements.

- 2026-11-28 (to Deputy Paper, JF1-ADOPT): adopt this repository into the collection; the mod's slug is `factory`, signed with the human's own maker identity (as for the other watane-mods). On the human's request Deputy Paper added this repository to the Codex `watane` environment (2026-11-28).

## Waiting on the human

- (2026-11-29, Deputy Rock) **Ahead (needed by JF1-3b): an OpenAI sign-in for Alice on the Mac.** JF1-3's outcome is a real OpenAI review session started from Alice's account (TECHNICAL 6, JF1-3 row "Alice's account"); no cloud team can sign in for her. When JF1-3b's last task reaches the real host, you sign the Codex/ChatGPT backend in on the Mac.

- (2026-11-29, Deputy Rock) **Ahead (needed by JF2, self-change): the V7 statements and the approved-updates decisions of TECHNICAL 5.** You chose (a) for JF1-3 (Human answers); JF2 still requires them before step 6 is complete.

## Friction

- (JF1-1, acted on by S171: a Claude cloud now runs the real host; the Codex environment still lacks watane-dev, an account setting) watane v0.1.0 needs an IPv6 loopback, which the Claude cloud lacks; `cloud-setup.sh` installs neither the `watane` host nor the crate allowlist; the `spec-adopt` skill was missing in the cloud; the foreman built all four tasks itself (0 implementer runs). Evidence: #7.

## Suite time
