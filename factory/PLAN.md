# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S216: After JF1 item 1, the implementer runs on checked Claude tools with Alice's judge (main line)

Sketched 2026-11-30 by Deputy Scissors. Builder claude by rule 4 (the Codex environment has no watane-dev for this repository); reviewer codex (GPT-6 Sol). spec-check not run: the slice records what it built in TECHNICAL 6 item 1, as S208 did for item 2; the reviewer checks the spec diff. Gate scan: item 1 waited on E (landed, agentic-harness S127) and the judge account (the judge is Jev, Human answers); the measured check budget is E's (harness 17). Item 3 (JF2) still waits on the human (below). Also fixes #48, which touches the same files (`logic/src/delegation.rs`).

Why now: item 2 merged (S208); item 1 waited only on the judge, which is answered.

Story: Alice picks a checked Claude profile (the checked provider of harness stage E, her judge) for the implementer. Each tool call of that session is checked before it runs; Foreman shows the check, the verdict and its reason. A denied, unsure or failed check blocks that action and says why; the run's evidence keeps the verdicts apart from the review, which stays the other vendor's top-level session.

Outcomes (user-sim on `watane-dev serve` with dev's scripted judge; a check against Jev is the deputy's Mac probe):
1. Alice selects a checked Claude profile for the implementer and sees, per tool call, `checking`, then the verdict and its reason.
2. A denied or unsure call is blocked with its reason; a judge failure (timeout, error, breaker) leaves the action blocked, with no unchecked fallback.
3. The run's evidence keeps judge verdicts separate from the review: a verdict never counts as the review or the merge decision, and the review stays a top-level session on the other vendor.
4. #48: a child whose kernel state is unknown after a lost root no longer stays counted live forever, and stop-delegation can clear it (`Fixes #48`).
5. The PR names the Mac probe that remains (a real Jev verdict) and what it must show.

Touches: `logic/`, `ui/`, `tests/`, `spec/TECHNICAL.md` (6, "After JF1" item 1, only to record what was built). Interfaces: a client of agentic-harness's checked provider and `mods:agent@0.1.0/sessions` exactly as its TECHNICAL writes them, and of watane `agent-access` as host 19 writes it; a needed change goes back as `BLOCKED`. Constraints: no new grant beyond TECHNICAL 4, else `BLOCKED`; the scoped read-only evidence toolset is left out unless its provider and consent use the existing host contract unchanged; the factory never holds the judge's key. Protects: *core*. Boundary: TECHNICAL 4 (the mod's authority): the adversary runs.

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
