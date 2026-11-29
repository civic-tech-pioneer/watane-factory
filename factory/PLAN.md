# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S186: JF1-3b, Alice runs the independent OpenAI review from Foreman (main line)

Sketched 2026-11-29 by Deputy Rock. Builder claude by rule 3 (last two handed out: watane S185 codex, S183 codex); reviewer codex. Preflight: CI pins watane v0.1.1 (has the host `streams` and `agent-access` S176 used); the Claude cloud built and ran S176 on the real host; the Codex environment has no watane-dev for this repository (reviews only); rulesets allow `slice/*` pushes and a plain merge. Gate scan: the human-only gates for this slice and the next ones are under Waiting on the human ("Ahead"); V7 sequencing is answered (a).

Why now: S176 merged the implementer session; JF1-3a (S174) left a stand-in review attempt that only a test or dev build drives. This slice replaces it with a real OpenAI review session, so JF1 runs end to end.

Story: from a run at checking with passing evidence, Alice starts an OpenAI reviewer under her authorized tool-free OpenAI profile. Foreman shows the evidence revision, head and actual reviewing vendor; the reviewer receives the brief, diff and checks, and Alice can add same-head excerpts. Alice reads the reply and confirms its verdict and findings; changes requested lead to another build attempt; a changed head puts the run back at checking with the prior verdict kept at its own head. Then her guarded merge and receipt, as S174 built (FUNCTIONAL JF1 outcomes 4 and 6's review cases; TECHNICAL 2, and 5's V7 row as the human answered it).

Outcomes (user-sim on `watane-dev serve` with dev's fakes; a real-host run where the cloud allows it):
1. Alice starts the review from passing evidence and sees revision, head and vendor; the session has no checkout and no tools.
2. The reviewer's reply is shown; Alice confirms verdict and findings; an approval at the current head makes the run ready for her; changes requested lets her start another build attempt.
3. A new head returns the run to checking, keeps the old verdict at its head, and a stale reply or stale page action cannot restore readiness.
4. Missing account, unavailable profile, a lost session or an unusable reply each show step, reason and last evidence; after a reload an unresolved start is reconciled before a new attempt.
5. TECHNICAL 5's row "V7 statements and sequencing" records the human's answer (a) with spec-change; no statement is signed or published.

Touches: `logic/`, `ui/`, `tests/`, `spec/TECHNICAL.md` (2 and the 5 row). Interfaces: a client of agentic-harness `mods:agent@0.1.0/sessions` exactly as its TECHNICAL 2.3 and 9 write it, and of watane `agent-access` as host 19 writes it; a needed change goes back as `BLOCKED`. Constraints: no web or shell tools for the reviewer; no new grant beyond TECHNICAL 4, else `BLOCKED`; the real OpenAI sign-in is the human's on the Mac (Waiting on the human, "Ahead"): the cloud's last task runs on dev's fakes, and names the Mac run that remains. Protects: *core*. Boundary: TECHNICAL 4 (the mod's authority): the adversary runs if the diff touches its files.

## Sketched

## Done

## Deputy decisions

- 2026-11-29 (Deputy Rock, rung 1): JF1-2b needs no shell path. The factory starts its implementer under the Claude profile Alice authorized; with the host's shell run stubbed (watane host TECHNICAL 19.3, Q39/Q42) and V27 undecided, that is a file-tools profile today, which edits but cannot run tests. Clause: TECHNICAL 6 row JF1-2 ("use the implementer path actually authorized") and 5 row N5 (file-tools-only "could use the current claude-code provider without waiting"). Undo: require a shell profile in Foreman once the shell path lands.

- 2026-11-28 (Deputy Scissors): JF1-1 merged with user-sim `not run (environment)`: neither cloud can run watane's real host (#7); the builder's Chromium checks of all four outcomes on `watane-dev serve`, the reviewer's validators and adversary HELD, and CI's macOS gate stand in. Clause: deputy skill 6.1 (outcomes checked on the real programs). Undo: a user-sim run of JF1-1 once a cloud can run the host (#7).

## Human answers

- 2026-11-29 (to Deputy Rock): **V7 sequencing for JF1-3: (a)**. A supervised first cut on GitHub evidence precedes the V7 statements: Alice carries PR, head, checks and review by hand, her merge is a local receipt bound to the head; signed statements (slice intent, verdict at a head, merge decision, release) come in a later slice. JF1-3b writes this into TECHNICAL 5 row "V7 statements and sequencing" with spec-change. Undo: a migration of local receipts to statements.

- 2026-11-28 (to Deputy Paper, JF1-ADOPT): adopt this repository into the collection; the mod's slug is `factory`, signed with the human's own maker identity (as for the other watane-mods). On the human's request Deputy Paper added this repository to the Codex `watane` environment (2026-11-28).

## Waiting on the human

- (2026-11-29, Deputy Rock) **Ahead (needed by JF1-3b): an OpenAI sign-in for Alice on the Mac.** JF1-3's outcome is a real OpenAI review session started from Alice's account (TECHNICAL 6, JF1-3 row "Alice's account"); no cloud team can sign in for her. When JF1-3b's last task reaches the real host, you sign the Codex/ChatGPT backend in on the Mac.

- (2026-11-29, Deputy Rock) **Ahead (needed by JF1-3b): a project with required gates and a head-guarded merge that Alice can use** (TECHNICAL 6, JF1-3 row). Which repository (watane-factory itself, or a scratch repository), and may its ruleset require a check and a reviewed head? A repository setting, so yours.

- (2026-11-29, Deputy Rock) **Ahead (needed by "After JF1" 1, checked roles): a real judge account.** Checked Claude roles wait on stage E's judge account and measured check budget (TECHNICAL 6, After JF1 item 1). Not needed by JF1.

- (2026-11-29, Deputy Rock) **Ahead (needed by JF2, self-change): the V7 statements and the approved-updates decisions of TECHNICAL 5.** You chose (a) for JF1-3 (Human answers); JF2 still requires them before step 6 is complete.

## Friction

- (JF1-1, acted on by S171: a Claude cloud now runs the real host; the Codex environment still lacks watane-dev, an account setting) watane v0.1.0 needs an IPv6 loopback, which the Claude cloud lacks; `cloud-setup.sh` installs neither the `watane` host nor the crate allowlist; the `spec-adopt` skill was missing in the cloud; the foreman built all four tasks itself (0 implementer runs). Evidence: #7.

## Suite time
