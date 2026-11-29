# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S176: JF1-2b, Alice runs the implementer session from Foreman (main line, consumer half)

Sketched 2026-11-29 by Deputy Rock. Builder claude, reviewer codex: rule 3 says Codex (last two handed out: watane S175 codex, S174 claude), but the Codex `watane` environment still has no Cargo or watane-dev for this repository (S173's reason). spec-check not run: S173 and S174 checked TECHNICAL 1.2 and 6 against FUNCTIONAL JF1; this slice adds no new rule there. In flight (cloud, builder claude, routine `trig_0151gLc4NL5aZnjh45WcGxMr`, 00:52 UTC). Delivered 01:23 as PR #28 without S176-5 (providers still open then); CI `gate` red only on the template's watane-dev v0.1.0 pin (watane PLAN, Waiting on the human). 03:42 UTC (Deputy Paper): continue routine `trig_01BfbnBf2VcxBY53GDqUHXfg` for S176-5 on the real host, both providers merged; then Codex review r1. Re-delivered 04:26 (S176-5 on the real host: 5/5 outcomes, 21/21 checks). r1 (Codex GPT-6 Sol, https://chatgpt.com/local/6b0ba9c5-45e4-83ed-ae43-cca985dfb050): 4/0, changes (F1.1 adversary breach: an unreadable turn lets a second attempt start; F1.2 legacy run advances without a session; F1.3 only the first live run syncs; F1.ci the CI pin, with the human). Accepted risk: a session beyond 1,024 list entries reads as lost (TECHNICAL 4). Answer r1 routine `trig_01JXULoaWGN2StQ85KJW66HA` 04:57 UTC.

Why now: harness F is built and approved on its branches (agentic-harness S170, PR civic-tech-pioneer/agentic-harness#158; watane S172, PR civic-tech-pioneer/watane#145); S173 left a stand-in where the session goes. The "waits on V27" claim was checked: the shell path is blocked (host stubs `claude-code-shell.start`, no shell provider, V27 undecided), but JF1-2 does not need it (Deputy decisions).

Story: from a run with a confirmed checkout (S173), Alice picks an authorized Claude implementer profile, starts the implementer in her checkout, answers the host's folder prompt, watches progress and transcript, answers tool asks, stops it, and after a reload finds the same run and transcript with no second session (FUNCTIONAL JF1 outcome 2 and the implementer cases of outcome 6; TECHNICAL 2).

Outcomes (user-sim on `watane-dev serve` with dev's fakes; the last task on the real host once S170 and S172 merged):
1. Foreman lists only the Claude profiles authorized to this mod; with none, or a denied folder consent, the step shows the reason and starts nothing.
2. Alice starts the implementer with `start-in-folder` in her confirmed checkout; Foreman shows progress, the transcript, and each tool ask, which she answers from Foreman.
3. Stop and interrupt work from Foreman; a lost session or an uncertain start shows the affected step and last evidence, and is reconciled (session id, transcript cursor, request key) before a new attempt can start.
4. Reload during work restores the run and transcript and attaches to the same session; no second session starts.
5. A usable result moves the run to checking (S173's flow, unchanged); S173's stand-in implementer is gone from the release build.

Touches: `logic/`, `ui/`, `wit/` (the `mods:agent@0.1.0/sessions` import), `tests/`, `mod.toml` (the import), `spec/TECHNICAL.md` (2, only what the build settles). Interfaces: a client of agentic-harness `mods:agent@0.1.0/sessions` exactly as its TECHNICAL 2.3 and 9 write it, and of watane `agent-access` as host 19 writes it on S172's branch; a needed change goes back as `BLOCKED`. Beside: build against S170's and S172's branches as they stand, edit none of their files, merge their main once each merges. Constraints: no OpenAI session (JF1-3b); no shell requirement: the implementer runs under whatever Claude profile Alice authorized; no new grant beyond what TECHNICAL 4 lists, else `BLOCKED`. Protects: *core*. Boundary: TECHNICAL 4 (the mod's authority): the adversary runs if the diff touches its files.
## Sketched

## Done

## Deputy decisions

- 2026-11-29 (Deputy Rock, rung 1): JF1-2b needs no shell path. The factory starts its implementer under the Claude profile Alice authorized; with the host's shell run stubbed (watane host TECHNICAL 19.3, Q39/Q42) and V27 undecided, that is a file-tools profile today, which edits but cannot run tests. Clause: TECHNICAL 6 row JF1-2 ("use the implementer path actually authorized") and 5 row N5 (file-tools-only "could use the current claude-code provider without waiting"). Undo: require a shell profile in Foreman once the shell path lands.

- 2026-11-28 (Deputy Scissors): JF1-1 merged with user-sim `not run (environment)`: neither cloud can run watane's real host (#7); the builder's Chromium checks of all four outcomes on `watane-dev serve`, the reviewer's validators and adversary HELD, and CI's macOS gate stand in. Clause: deputy skill 6.1 (outcomes checked on the real programs). Undo: a user-sim run of JF1-1 once a cloud can run the host (#7).

## Human answers

- 2026-11-28 (to Deputy Paper, JF1-ADOPT): adopt this repository into the collection; the mod's slug is `factory`, signed with the human's own maker identity (as for the other watane-mods). On the human's request Deputy Paper added this repository to the Codex `watane` environment (2026-11-28).

## Waiting on the human

- (2026-11-29, Deputy Rock) **V7 sequencing for JF1-3** (TECHNICAL 5, row "V7 statements and sequencing"; Door H: watane VISION goal V7). JF1-3b (the OpenAI review session and Alice's recorded merge) is the next main-line slice once S176 merges, and its row waits on this. Options: (a) a supervised first cut on GitHub evidence: Alice carries PR, head, checks and the review by hand, as JF1 already says, and signed statements (slice intent, verdict at a head, merge decision, release) come in a later slice; (b) define and sign those statements before JF1-3. Recommendation (a): JF1 is supervised by design, the receipt already binds the head, and nothing is published as a statement. Undo: (a) a migration of local receipts to statements; (b) none.

## Friction

- (JF1-1, acted on by S171: a Claude cloud now runs the real host; the Codex environment still lacks watane-dev, an account setting) watane v0.1.0 needs an IPv6 loopback, which the Claude cloud lacks; `cloud-setup.sh` installs neither the `watane` host nor the crate allowlist; the `spec-adopt` skill was missing in the cloud; the foreman built all four tasks itself (0 implementer runs). Evidence: #7.

## Suite time
