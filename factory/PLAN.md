# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight


## Sketched

### S192: Foreman upkeep, the S174 user-sim nits (upkeep lane)

Sketched 2026-11-29 by Deputy Scissors. Builder claude by rule 4 (rule 3 says Codex, but the Codex environment has no watane-dev for this repository, so it cannot run the gate or the preview); reviewer codex. Exempt from size (upkeep). spec-check not run: wording and display only. Gate scan: JF1 is complete (S186); the next main-line work ("After JF1" checked roles, JF2, the real OpenAI run on the Mac) waits on the human, under Waiting on the human.

Issues: #24 (S174 user-sim, four Foreman nits: the implementer attempt still reads "active" after the merge; Evidence revisions do not show each revision's review; the confirm dialog opens before the input is validated; a repository URL with an uppercase scheme gets the generic format error).

Outcomes: each nit is gone on `watane-dev serve` with dev's fakes (a user-sim check per nit); the PR body says `Fixes #24`; CI green.

Touches: `ui/`, `logic/` only where a nit's state lives there, `tests/`. Constraints: no interface, format or grant change; a needed one goes back as `BLOCKED`. Protects: *polish*.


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
