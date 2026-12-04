# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S363 watane-factory upkeep: the checks-panel test uses real record shapes and covers the panel in place (#64) (upkeep lane)
Sketched 2026-12-04 15:35 UTC by Deputy Scissors. Builder Claude (rule 3: S361, S362 Codex), reviewer Codex. Upkeep lane; exempt from the size rule. No spec-check: no spec rule changes.
1. #64 P1.1, P1.2 (polish): the fixtures of `tests/foreman-checks.test.js` match the record `foreman.runs` returns (check kind from `wit/world.wit:91`, a backend on each attempt), so the Backend row shows a real value.
2. #64 P1.3 (core): a test at the `runView` level shows the checks panel in its place on the Foreman page and the start box coming back after a building run's failed checked attempt. Fixes #64.
- Touches: `tests/` only. No behaviour, interface or page change: no deputy compare.

## Done

## Deputy decisions

- 2026-11-29 (Deputy Rock, rung 1): JF1-2b needs no shell path. The factory starts its implementer under the Claude profile Alice authorized; with the host's shell run stubbed (watane host TECHNICAL 19.3, Q39/Q42) and V27 undecided, that is a file-tools profile today, which edits but cannot run tests. Clause: TECHNICAL 6 row JF1-2 ("use the implementer path actually authorized") and 5 row N5 (file-tools-only "could use the current claude-code provider without waiting"). Undo: require a shell profile in Foreman once the shell path lands.

- 2026-11-28 (Deputy Scissors): JF1-1 merged with user-sim `not run (environment)`: neither cloud can run watane's real host (#7); the builder's Chromium checks of all four outcomes on `watane-dev serve`, the reviewer's validators and adversary HELD, and CI's macOS gate stand in. Clause: deputy skill 6.1 (outcomes checked on the real programs). Undo: a user-sim run of JF1-1 once a cloud can run the host (#7).

## Human answers

- **2026-12-01 ~20:50 UTC, the human, on S265's design (PR #58, closed unmerged): no generic mechanism.** "We do not need a generic solution for this whole problem on all levels. All we needed was simply a parameter so that clients of these capabilities can inject a signature if need be. That's all. Nothing more." Propagation is "a user responsibility or a mod developer responsibility. I do not want a generic interface for it at this moment." None of the design's costly choices (statement format, sign request, interaction token, `caller.interaction`) is needed now. The design stays on branch `slice/S265` as a record.
- 2026-12-01 ~19:55 UTC (relayed by the sync session): **JF2-V7: "Sounds good"**: the deputy drafts the V7 signed-statements and approved-updates design (TECHNICAL 5) as a design slice with recommendations; the human vetoes. Same day, on D-AUTH (collective-stack ledger): "It has to be guaranteed from the place where the user interacts. That user interaction probably needs to have some kind of signature, and that needs to propagate through everything. So we should make room to have such a signature propagate. But I don't think we need to concern ourselves with necessarily the verification parts". The design covers both.

- 2026-11-25, the human (to deputy-5), repeated 2026-11-30 ("I already told this. Please prevent this from popping up again"): **the judge is Jev.** Its key is `TYPESAFE_API_KEY` on the Mac only (never read into a context or log, never a GitHub or cloud secret); spending limits are set at Jev. Every check against the real judge is a deputy probe on the Mac; cloud teams use the scripted judge. Source: agentic-harness PLAN, Human answers. Never ask again.

- 2026-11-30 (in the human's sync session): **the guarded-merge project for JF1-3 is a new scratch repository**, https://github.com/civic-tech-pioneer/factory-sandbox (public). Its ruleset on `main` (id 28372859, no bypass): changes by pull request only (0 approvals required, since Alice authors and merges; stale reviews dismissed on push), the Actions job `check` must pass on a head up to date with `main` (strict), no force push, no deletion. A direct push to `main` was refused (GH013). The head guard of the merge itself is Foreman's (merge only at the reviewed head). Undo: delete the repository.

- 2026-11-29 (to Deputy Rock): **V7 sequencing for JF1-3: (a)**. A supervised first cut on GitHub evidence precedes the V7 statements: Alice carries PR, head, checks and review by hand, her merge is a local receipt bound to the head; signed statements (slice intent, verdict at a head, merge decision, release) come in a later slice. JF1-3b writes this into TECHNICAL 5 row "V7 statements and sequencing" with spec-change. Undo: a migration of local receipts to statements.

- 2026-11-28 (to Deputy Paper, JF1-ADOPT): adopt this repository into the collection; the mod's slug is `factory`, signed with the human's own maker identity (as for the other watane-mods). On the human's request Deputy Paper added this repository to the Codex `watane` environment (2026-11-28).

## Waiting on the human

- (2026-12-01 ~12:25 UTC, the human, relayed by the sync session) **Done: the real Sign in with ChatGPT on the Mac succeeded** (watane main 19698a53, home ~/.watane). JF1-3's real review run, a deputy Mac probe, is unblocked; it follows watane's one real `openai` stream reply (S210 outcome 5).

## Friction

- (JF1-1, acted on by S171 and, for Codex, the watane environment's 2026-11-30 setup: S216 r1 built watane-dev and the host in Codex and ran user-sim there) watane v0.1.0 needs an IPv6 loopback, which the Claude cloud lacks; `cloud-setup.sh` installs neither the `watane` host nor the crate allowlist; the `spec-adopt` skill was missing in the cloud; the foreman built all four tasks itself (0 implementer runs). Evidence: #7.

## Suite time
