# Done

- [x] **JF1-1 · Plan and hand off** (watane step 6, the main line). In flight (cloud, builder claude, reviewer codex: the repository joined the Codex `watane` environment 2026-11-28; routine `trig_0115fFChXSGujUeQtnujmzEk` 07:35 UTC). Sketched 2026-11-28 by Deputy Paper on the human's JF1-ADOPT answer. r1 (Codex https://chatgpt.com/local/6b0a899e-5a40-83eb-9766-6fe08082d057): 1/1; answers 71cb708, CI green; r2 Codex review https://chatgpt.com/local/6b0a9721-1714-83ed-b13d-23c90310407f on GPT-6 Sol, 08:55 UTC (Deputy Scissors).
  Story: Alice installs the factory mod (slug `factory`) in watane and uses its two pages, Planning and Foreman, to dispatch one real slice's brief as a versioned snapshot, preview it, import it and find it again after a reload.
  First task: adopt the design. Copy watane `spec/design/factory/VISION.md`, `FUNCTIONAL.md` and `TECHNICAL.md` (at watane main) into `spec/` here with the spec-adopt skill, so the chain in config.toml exists; watane's copy becomes a pointer in a later watane slice, not this one.
  Outcomes (FUNCTIONAL JF1 outcome 1, TECHNICAL 1.1), each checked by a user-sim in the installed mod on watane-dev's real host:
  1. Planning shows project, plan revision, slice, base, branch, scope, acceptance and decisions; Alice dispatches and copies one snapshot (version 1, the fields and limits of TECHNICAL 1.1).
  2. Foreman previews a pasted snapshot with the same fields and imports it only on Alice's confirmation; a malformed, unsupported-version, duplicate- or unknown-key, or over-32-KiB input shows its problem and creates no run.
  3. After a reload the exported snapshot and the imported run are both still there; editing the Planning draft leaves the imported brief unchanged (immutable copy, its own run id).
  4. A snapshot with an open decision imports and shows what is open; the implementer start action is refused while any decision is open (the start itself is JF1-2's: here only the refusal and its words).
  Touches: the whole repository (new: `mod.toml` with `repository` naming this repo, the mod's source, its two pages, its tests, `spec/`). Interfaces: the snapshot format of TECHNICAL 1.1 (a format a person pastes: Door C, settled for JF1 by S150) and the mod's WIT world as watane-dev's template gives it; no new host interface, no agent session (JF1-2 needs harness F's profiles). Constraints: the pages fetch no Git data; no network grant; storage in the mod's own state. Protects: *core*. Size: a whole capability (a new mod with two pages). spec-check: run on the adopted files by the first task.

  Merged 2026-11-28 ~09:15 UTC by Deputy Scissors (PR #4, rebase). Digest: Alice can install the factory mod, dispatch a slice as a versioned snapshot in Planning, preview and import it in Foreman, and find both again after a reload. Builder claude, reviewer codex (GPT-6 Sol); rounds r1 1/1, r2 0/0. Suite: `watane-dev test` 5 s warm, ~25 s cold. In flight ~1 h 40 min. Accepted limits: #6.


### S171: a cloud team runs the real watane host (upkeep, guard)

Sketched 2026-11-28 by Deputy Paper. Builder claude, against rule 3's count (Codex's turn): the outcome is a run in the Claude cloud, which only a Claude team can check; reviewer codex. In flight (cloud, builder claude, routine `trig_014ffszc14jdhJs1c562iWj9`, 19:36 UTC). Delivered PR #11, CI green, its user-sim ACCEPTED JF1-1 on the real host (#7); r1 Codex review https://chatgpt.com/local/6b0b49b4-75b4-83ed-b54e-2c06c3b6804c 21:40 UTC. Smaller than the size rule: it unblocks the user-sim of every slice of this repository (evidence #7).

Issues: #7, #6. Outcomes: `.claude/factory/cloud-setup.sh` installs `watane-dev` and the `watane` host from a watane commit at or after S101 (00cd4872, the IPv4-only fallback; v0.1.0 predates it) and the crate allowlist; in the Claude cloud, a user-sim of JF1-1's four outcomes runs on the real host and its result is posted on #7 (which closes on success, or gets the next step); #6's two lines land in TECHNICAL 1.1; CI green.

Touches: `.claude/factory/`, `spec/` (1.1 only), `factory/`. Constraints: no change to watane itself (a watane fix it needs becomes a watane issue, and the outcome names it); the Codex environment's setup is an account setting, not this slice's (say what it would need in #7). Protects: *guard*.

Merged 2026-11-28 ~21:55 UTC by Deputy Paper (PR #11, rebase). Digest: a Claude cloud team of this repository starts with watane-dev, the watane host and the crate allowlist, and runs its user-sim on the real host (JF1-1 ACCEPTED, #7). Builder claude, reviewer codex, 1 round (0/0). ~2.3 h in flight.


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

  Merged 2026-11-28 ~23:00 UTC by Deputy Scissors (PR #16, rebase). Digest: in Foreman, Alice confirms her checkout, takes a run through a stand-in implementer to checking, records her PR, head, diff and required checks, and sees each evidence revision across reloads. Builder claude, reviewer codex (GPT-6 Sol); r1 0/1. Suite: local gate 30 unit tests, 92 contract steps; CI gate 1m08s. In flight ~1 h. Accepted limits and polish: #19, #18.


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

  Merged 2026-11-29 ~00:15 UTC by Deputy Scissors (PR #22, rebase). Digest: Alice records a (stand-in) review of the exact evidence revision, sees Ready only for the latest approval on passing checks, records her head-guarded merge receipt, and Planning shows the slice done with its receipt. Builder claude, reviewer codex (GPT-6 Sol); r1 0/0; user-sim by a Claude cloud on the real host (ACCEPTED), since the Codex environment has no watane-dev. Suite: 11.6 s warm. In flight ~1 h 10 min. Closed #18, #19; user-sim polish: #24.

### S176: JF1-2b, Alice runs the implementer session from Foreman (main line, consumer half)

Sketched 2026-11-29 by Deputy Rock. Builder claude, reviewer codex: rule 3 says Codex (last two handed out: watane S175 codex, S174 claude), but the Codex `watane` environment still has no Cargo or watane-dev for this repository (S173's reason). spec-check not run: S173 and S174 checked TECHNICAL 1.2 and 6 against FUNCTIONAL JF1; this slice adds no new rule there.

Why now: harness F is built and approved on its branches (agentic-harness S170, PR civic-tech-pioneer/agentic-harness#158; watane S172, PR civic-tech-pioneer/watane#145); S173 left a stand-in where the session goes. The "waits on V27" claim was checked: the shell path is blocked (host stubs `claude-code-shell.start`, no shell provider, V27 undecided), but JF1-2 does not need it (Deputy decisions).

Story: from a run with a confirmed checkout (S173), Alice picks an authorized Claude implementer profile, starts the implementer in her checkout, answers the host's folder prompt, watches progress and transcript, answers tool asks, stops it, and after a reload finds the same run and transcript with no second session (FUNCTIONAL JF1 outcome 2 and the implementer cases of outcome 6; TECHNICAL 2).

Outcomes (user-sim on `watane-dev serve` with dev's fakes; the last task on the real host once S170 and S172 merged):
1. Foreman lists only the Claude profiles authorized to this mod; with none, or a denied folder consent, the step shows the reason and starts nothing.
2. Alice starts the implementer with `start-in-folder` in her confirmed checkout; Foreman shows progress, the transcript, and each tool ask, which she answers from Foreman.
3. Stop and interrupt work from Foreman; a lost session or an uncertain start shows the affected step and last evidence, and is reconciled (session id, transcript cursor, request key) before a new attempt can start.
4. Reload during work restores the run and transcript and attaches to the same session; no second session starts.
5. A usable result moves the run to checking (S173's flow, unchanged); S173's stand-in implementer is gone from the release build.

Touches: `logic/`, `ui/`, `wit/` (the `mods:agent@0.1.0/sessions` import), `tests/`, `mod.toml` (the import), `spec/TECHNICAL.md` (2, only what the build settles). Interfaces: a client of agentic-harness `mods:agent@0.1.0/sessions` exactly as its TECHNICAL 2.3 and 9 write it, and of watane `agent-access` as host 19 writes it on S172's branch; a needed change goes back as `BLOCKED`. Beside: build against S170's and S172's branches as they stand, edit none of their files, merge their main once each merges. Constraints: no OpenAI session (JF1-3b); no shell requirement: the implementer runs under whatever Claude profile Alice authorized; no new grant beyond what TECHNICAL 4 lists, else `BLOCKED`. Protects: *core*. Boundary: TECHNICAL 4 (the mod's authority): the adversary runs if the diff touches its files.

  Merged 2026-11-29 13:18 UTC by Deputy Rock (PR #28, squash). Digest: from a run with a confirmed checkout, Alice picks an authorized Claude implementer profile, starts the implementer in her checkout, answers the folder prompt, watches progress and transcript, answers tool asks, stops it, and after a reload finds the same run and transcript with no second session (JF1 outcome 2, implementer cases of outcome 6), on the real host. Builder claude, reviewer codex (GPT-6 Sol), 3 rounds (4/0, 2/0, 1/0 = only the CI pin); held until watane v0.1.1 and the template bump (watane-mods#11), then the pin line on the branch, gate green. Accepted: a session past 1,024 list entries reads as lost; a transient transcript read failure right after a reload (TECHNICAL 1.2). In flight ~12.5 h (most of it held on the pin).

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

  Merged 2026-11-29 17:51 UTC by Deputy Scissors (PR #34, rebase 41241fb3). Digest: from passing evidence Alice starts a tool-free OpenAI reviewer, sees revision, head and vendor, reads the reply and confirms its verdict; a new head returns the run to checking and keeps the old verdict at its head; only an `agent` message counts as the reply. JF1 now runs end to end on the fakes; V7 (a) recorded in TECHNICAL 5. Builder claude, reviewer codex (GPT-6 Sol); r1 3/2, r2 1/1, r3 1/0 (cut by the deputy: one-role allow-list), r4 0/0 approve; adversary HELD; user-sim ACCEPTED on the builder's real-kernel preview, limited in the reviewer's cloud. Accepted risks (TECHNICAL 4): the reviewing session may change between two excerpt sends of one batch; a reply past the stored cursor may count if the transcript changes between sync and confirmation. The real OpenAI sign-in run on the Mac remains (Waiting on the human). About 4.5 h in flight.

### S192: Foreman upkeep, the S174 user-sim nits (upkeep lane)

Sketched 2026-11-29 by Deputy Scissors. Builder claude by rule 4 (rule 3 says Codex, but the Codex environment has no watane-dev for this repository, so it cannot run the gate or the preview); reviewer codex. Exempt from size (upkeep). spec-check not run: wording and display only. Gate scan: JF1 is complete (S186); the next main-line work ("After JF1" checked roles, JF2, the real OpenAI run on the Mac) waits on the human, under Waiting on the human.

Issues: #24 (S174 user-sim, four Foreman nits: the implementer attempt still reads "active" after the merge; Evidence revisions do not show each revision's review; the confirm dialog opens before the input is validated; a repository URL with an uppercase scheme gets the generic format error).

Outcomes: each nit is gone on `watane-dev serve` with dev's fakes (a user-sim check per nit); the PR body says `Fixes #24`; CI green.

Touches: `ui/`, `logic/` only where a nit's state lives there, `tests/`. Constraints: no interface, format or grant change; a needed one goes back as `BLOCKED`. Protects: *polish*.

  Merged 2026-11-29 18:41 UTC by Deputy Rock (PR #36, rebase 9ca3bc42; builder claude, reviewer codex; r1 0/1 approve; ~45 min in flight). Digest: the four S174 Foreman nits are gone (#24 closed); an uppercase repository URL is refused with a message that says so. User-sim not run (environment, watane-dev missing in both clouds; precedent JF1-1, #7). Polish P1.1 as #37.

### S194: Foreman upkeep, S192 polish (upkeep lane)

Sketched 2026-11-29 by Deputy Rock. Builder claude by rule 3 (last two handed out: S193 codex, S190 codex) and rule 4 (the Codex environment has no watane-dev here); reviewer codex. Exempt from size (upkeep). spec-check not run: display only, the AC is S192-2's. Gate scan: unchanged; the main line waits on the human (Waiting on the human).

Issues: #37 (an approved review with findings shows `#k approved (m findings)`; S192-2 AC2 says `#k approved`; the count shows only for changes requested).

Outcomes: an approved review with one finding renders `#k approved` (a test); a changes-requested review keeps its count; the PR body says `Fixes #37`; CI green.

Touches: `ui/`, `tests/`. Constraints: no interface, format or grant change. Protects: *polish*.

  Merged 2026-11-29 ~20:00 UTC by Deputy Rock (PR #39, rebase fc7c9627; builder claude, reviewer codex; r1 0/1 approve; ~80 min in flight). Digest: an approved review with findings now reads `#k approved` (#37 closed). Polish P1.1 (the new label tests are not in the gate) as #40.

### S195: Foreman upkeep, label tests into the gate (upkeep lane)

Sketched 2026-11-29 by Deputy Rock. Builder claude by rule 4 (the Codex environment has no watane-dev here); reviewer codex. Exempt from size (upkeep). spec-check not run: no rule changes. Gate scan: unchanged; the main line waits on the human.

Issues: #40 (the Node label tests added by S194 pass locally, but neither the gate of `factory/config.toml` nor CI runs them, so #37's behaviour has no guard).

Outcomes: the gate (and so CI) runs the UI's Node tests; a deliberately broken label fails the gate (shown once in the PR); the PR body says `Fixes #40`; CI green.

Touches: `factory/config.toml` (the gate line), the gate script or CI workflow it calls, `tests/` or `ui/` test wiring. Constraints: no product change; keep the gate's wall time within its budget. Protects: *guard*.

  Merged 2026-11-29 ~20:45 UTC by Deputy Paper (PR #42, rebase 173c8eca; builder claude, reviewer codex GPT-6 Sol; r1 0/0 approve; ~40 min in flight). Digest: the gate (check.sh and CI's gate job) now runs the UI's Node tests, so a broken review label fails it (#40 closed). User-sim ACCEPTED; adversary not run (no boundary).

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

  Merged 2026-11-30 ~16:35 UTC by Deputy Paper (PR #46, rebase; builder claude, reviewer codex GPT-6 Sol, user-sim Claude cloud; r1 2/1, r2 2/0, r3 1/0, r4 1/0 cut, r5 0/0 approve + user-sim ACCEPTED; ~10 h in flight). Digest: Alice's planning session delegates a bounded round to a foreman child and sees it live, with limits; after the root ends, a child stops counting live only when the kernel lists it idle under its expected profile. Cut at r4: the unknown-state child and clearing it are #48. Experiment: the build ran the real kernel in a scripted preview and found the `task` allow-rule gap the fakes missed; Mac-only: a real model choosing task, real usage.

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

  Merged 2026-11-30 ~18:55 UTC by Deputy Rock (PR #50, rebase; builder claude, reviewer codex GPT-6 Sol; r1 0/2 approve, user-sim ACCEPTED in Codex, first Codex user-sim; ~2 h in flight). Digest: Alice's implementer runs on checked Claude tools, each call checked by her judge before it runs; fixes #48. Polish and two accepted limits: #51.

### S234: upkeep, S216's check lines and page tests, two known limits (#51)

Sketched 2026-12-01 06:15 UTC by Deputy Scissors. Builder claude by rule 3 (last two: S232 codex, S233 codex), reviewer codex. Exempt from size: upkeep lane, the only open upkeep issue here. spec-check not run: the spec edits are the two known-limit lines #51 names.

Issues: #51 (polish and two accepted limits from the S216 r1 review).

Outcomes:
1. `ui/checks.js` `checkLine` shows a check's reasons while it is still checking (the review's red case passes).
2. Page tests cover a checked start, ordered check lines and a refusal's display, and #48's cases: a lost resume, the other root states, stopping several children.
3. design/TECHNICAL.md records the two limits #51 names, in the rows it names (section 4, kernel answers boundary: an empty `toolCall.title` reads as absent; section 6, After JF1 item 1: a checked session may advance while its brief still checks).
4. The PR body lists `Fixes #51`; CI green.

Touches: `ui/`, its page tests, `design/TECHNICAL.md`. No interface change, no boundary crossed (two limits written down as already accepted).

  Merged 2026-12-01 ~07:30 UTC by Deputy Rock (PR #53, rebase; builder claude, reviewer codex GPT-6 Sol; r1 0/1 approve, user-sim ACCEPTED by source review; ~1.3 h in flight). Digest: the factory page shows a check's reasons while it still checks, with page tests for starts, check lines and refusals; fixes #51. Polish: #54.

### S263: the factory's pages in Drift, the house style

Sketched 2026-12-01 19:05 UTC by the Drift session's deputy (sibling of agentic-harness S261, attitudes S262). Builder claude (rule 4: the PR carries light/dark screenshots of each view, and this repository's Claude cloud ran Chromium on `watane-dev serve` since JF1-1), reviewer codex. Small on purpose: the human asked for one house style across watane and every mod today; it is one whole look. deputy compares.

Story: on 2026-12-01 the human chose Drift as the house style of watane and every mod (slick lines, soft corners: 12 px cards, 8 px controls; aurora ground with glass cards, a lit top edge and a 15% coloured glow; Geist for text, Space Mono for numbers and labels; cool neutrals and a peach-lilac-mint gradient). Alice opens Index, Planning and Foreman and sees them in Drift, light or dark as her system is set.

Source of Drift: `dev/template/ui/drift.css` and `dev/template/ui/fonts/` (Geist, Space Mono and their OFL texts) of civic-tech-pioneer/watane, from PR #322 (spec FUNCTIONAL 2.12 Look, F-LOOK-1 to F-LOOK-4; dev TECHNICAL 4.2). Copy them as they are on watane `main` after #322 merged. Design references: https://claude.ai/artifact/RYuTQRvgF9VC58Z6zjaZ5w (design system), https://claude.ai/artifact/KfVzrKiC8cWELAt39CW1zD (design page).

Outcomes:
1. The spec records the human's 2026-12-01 decision (spec-change: FUNCTIONAL names the house style for the three pages, with Drift's rules below; TECHNICAL says `ui/drift.css` and `ui/fonts/` are a copy of watane's template, not edited here).
2. `ui/index.html`, `ui/planning.html` and `ui/foreman.html` link the copied `drift.css` before `style.css`, as a new mod from `watane-dev new` does; `ui/fonts/` holds the fonts with their OFL texts, loaded by same-origin `@font-face` only (no CDN, no other site).
3. `ui/style.css` holds only what the factory adds on top of Drift: no colour, font or shape that Drift already gives. Every state (open, settled, pass, fail, pending, approve, request-changes, stopped, checking, a refusal) still shows by a word or mark, never by colour alone.
4. Drift's rules hold on all three pages in both themes: WCAG 2.2 AA (text 4.5:1, control edges and focus 3:1), controls at least 32 px, a visible focus ring, nothing moves under reduced motion, surfaces solid under reduced transparency, one primary action per view, undo over confirm where the page already offers either.
5. The PR body shows light and dark screenshots of each view (Index, Planning, Foreman with a run, Foreman's review and merge forms) on `watane-dev serve`; the gate and the Node tests pass; CI green.

Touches: `ui/` (html, `style.css`, new `drift.css` and `fonts/`), `tests/*.test.js` where a page test reads a class, `spec/FUNCTIONAL.md`, `spec/TECHNICAL.md`. No interface change, no boundary crossed, no `logic/` change.

Constraints: never reproduce the consent treatment (solid surface, ink double ring, mono consent mark): it is the watane app's alone (F-LOOK-4). Do not edit `drift.css` or the fonts; what the factory needs beyond Drift goes in `style.css`. No new script behaviour.

  Merged 2026-12-02 ~09:15 UTC by the Drift session deputy (PR #59, rebase af2923cd; builder claude, reviewer codex GPT-6 Sol; r1 1/0, r2 1/0, r3 0/0 approve, user-sim ACCEPTED; ~2.6 h in flight after watane #322 merged). Digest: Index, Planning and Foreman are in Drift, the house style, light or dark as the system is set; drift.css and the fonts are watane's template copies, style.css only adds the factory's layer; the spec records the human's 2026-12-01 decision.

### S359 watane-factory upkeep: a page-level test for the checks panel (#54) (upkeep lane)
Sketched 2026-12-04 14:42 UTC by Deputy Paper. Builder Codex (rule 3), reviewer Claude. Upkeep lane; exempt from the size rule.
1. #54 (core): a test renders the foreman page's checks panel (ui/foreman.js:657, :836-839) and asserts the checked heading, the rendered lines in their order, and that both start buttons are present and wired; a mutant that drops the heading, reorders the lines or unwires a button fails it. Fixes #54.
- Touches: tests/ (a page-level test); ui/foreman.js only for a test hook if one is unavoidable. No behaviour, interface or visible change: no deputy compare.

Done 2026-12-04 (PR #63, 9603d0fe): a page-level test covers the Foreman checks panel's heading, lines in order and both start buttons, and catches 9 of 9 mutants. Fixes #54. Builder Codex, reviewer Claude; 1 round (0/3). Polish #64. About 20 min in flight.

### S363 watane-factory upkeep: the checks-panel test uses real record shapes and covers the panel in place (#64) (upkeep lane)
Sketched 2026-12-04 15:35 UTC by Deputy Scissors. Builder Claude (rule 3: S361, S362 Codex), reviewer Codex. Upkeep lane; exempt from the size rule. No spec-check: no spec rule changes.
1. #64 P1.1, P1.2 (polish): the fixtures of `tests/foreman-checks.test.js` match the record `foreman.runs` returns (check kind from `wit/world.wit:91`, a backend on each attempt), so the Backend row shows a real value.
2. #64 P1.3 (core): a test at the `runView` level shows the checks panel in its place on the Foreman page and the start box coming back after a building run's failed checked attempt. Fixes #64.
- Touches: `tests/` only. No behaviour, interface or page change: no deputy compare.

Done 2026-12-04 (PR #66, 9ca5bbc3): the checks-panel test uses the record shapes that foreman.runs returns, and a runView-level test covers the panel in its place and the start box coming back. Fixes #64. Builder Claude, reviewer Codex; 1 round (0/0). About 1 h 20 min in flight. Suite times not recorded.
