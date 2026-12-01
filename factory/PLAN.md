# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S234: upkeep, S216's check lines and page tests, two known limits (#51)

Sketched 2026-12-01 06:15 UTC by Deputy Scissors. Builder claude by rule 3 (last two: S232 codex, S233 codex), reviewer codex. Exempt from size: upkeep lane, the only open upkeep issue here. spec-check not run: the spec edits are the two known-limit lines #51 names.

Issues: #51 (polish and two accepted limits from the S216 r1 review).

Outcomes:
1. `ui/checks.js` `checkLine` shows a check's reasons while it is still checking (the review's red case passes).
2. Page tests cover a checked start, ordered check lines and a refusal's display, and #48's cases: a lost resume, the other root states, stopping several children.
3. design/TECHNICAL.md records the two limits #51 names, in the rows it names (section 4, kernel answers boundary: an empty `toolCall.title` reads as absent; section 6, After JF1 item 1: a checked session may advance while its brief still checks).
4. The PR body lists `Fixes #51`; CI green.

Touches: `ui/`, its page tests, `design/TECHNICAL.md`. No interface change, no boundary crossed (two limits written down as already accepted).

## Sketched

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

- (JF1-1, acted on by S171 and, for Codex, the watane environment's 2026-11-30 setup: S216 r1 built watane-dev and the host in Codex and ran user-sim there) watane v0.1.0 needs an IPv6 loopback, which the Claude cloud lacks; `cloud-setup.sh` installs neither the `watane` host nor the crate allowlist; the `spec-adopt` skill was missing in the cloud; the foreman built all four tasks itself (0 implementer runs). Evidence: #7.

## Suite time
