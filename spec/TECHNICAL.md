# Factory mod · technical design (draft)

Adopted on 2026-11-28 (slice JF1-1) from watane `spec/design/factory/` at
[b9125d1](https://github.com/civic-tech-pioneer/watane/tree/b9125d14d50f2dc0f8ba5752ea81566dcc67c4cb/spec/design/factory).
This copy is the one that binds the factory mod; watane's becomes a pointer.

## 1. Parts and sources of truth

The draft distinguishes **planning** (plan, sketch and Alice's dispatch
decision) from **foreman** work (run records, session references, evidence and
review rounds). Both are pages of **one combined factory mod**, for now (§5,
Door H, 2026-11-26). The mod has one identity, so the host sees one origin
client for every session either page starts, and one consent scope: the
consents Alice grants it (host §19.7) hold for both pages. Profiles narrow
each session (§5, planning and foreman split).

The mod's source lives in one Git repository of its own under W29. Its
`mod.toml` `repository` names it, so the signed package carries the link,
and JF2 changes the factory through that repository. The repository is
`https://github.com/civic-tech-pioneer/watane-factory`, the slug is
`factory`, and the package is signed with the human's own maker identity
(human answer JF1-ADOPT, 2026-11-28).

### 1.1 Manual sketch snapshot (JF1)

Planning exports one versioned JSON object as copyable text. Alice copies it
and pastes it into Foreman, previews the parsed fields and explicitly imports
it. Planning keeps the exported snapshot. Foreman stores its own immutable
copy. Import creates an independently identified run. There is no live link
or shared mutable draft between the pages.

| Field | Value |
|---|---|
| `version` | Integer `1`. |
| `project` | Canonical GitHub repository URL, `https://github.com/<owner>/<repo>`, without credentials, query, fragment, trailing slash or `.git`. Compare owner and repo case-insensitively. |
| `slice` | Nonempty slice identifier from the plan, used with `project` and `plan_revision` to locate the sketch. |
| `plan_revision` | Full commit object ID in that repository at which Alice read `factory/PLAN.md`. Planning asks Alice to supply it. |
| `base` | Full commit object ID from which Alice prepares the checkout, independently of `plan_revision`. |
| `branch` | Valid Git short branch name for the slice. |
| `scope` | Nonempty text describing the allowed change and its limits. |
| `acceptance` | Ordered array of one or more nonempty observable criteria. Their one-based positions are the criterion IDs. |
| `decisions` | Array of objects with `status` (`settled` or `open`) and nonempty `text`. Empty when there are none. |

Object IDs are full hexadecimal Git IDs (40 or 64 digits, normalized to
lowercase), with one object format per run. Planning limits the exported
snapshot to 32 KiB (32,768 bytes) of UTF-8 JSON. Foreman applies the same
limit to the entire pasted input, including whitespace, before parsing.
Import rejects oversized input, unknown versions, duplicate or unknown keys,
missing fields and malformed values. It identifies the problem and creates
no run. The plan binding is the repository, plan
commit and slice identifier recorded with the exact imported fields. Alice
compares them with the committed plan before dispatch and confirms the
preview before import. The pages do not fetch Git data or establish that the
commit exists. To change an imported sketch, dispatch and import a new
snapshot and abandon the superseded run. A snapshot with an open decision
can be imported and inspected. The run stays at Dispatched and the
implementer start action is refused while any decision is open. Foreman
shows the open decisions and asks Alice to dispatch and import a new
snapshot with all decisions settled.

The checks run in this order, and the first failure is the answer, as a
problem with a stable `code` and a message that names the field (JF1-1):
the size (`too-large`); one JSON object (`malformed`); `version` present
(`missing-field`) and the integer `1` (`unsupported-version`, so a later
version is named as such and not as unknown keys); then, at the top level
and in each decision, a key given twice (`duplicate-key`), a key not in the
table (`unknown-key`) and a missing key (`missing-field`); then each value
in table order (`invalid-field`). Positions in messages are one-based, as
the criterion IDs (`acceptance[2]`, `decisions[1].text`). A nonempty text
is one with a character other than white space. A short branch name follows
`git check-ref-format --branch`. Owner and repository of `project` follow
GitHub's names: 1 to 39 letters, digits or inner hyphens; 1 to 100 letters,
digits, `.`, `-` or `_`, not `.`, `..` or ending in `.git`. The exported
text is the fields in table order as two-space indented JSON, and Planning
applies the same checks to the draft before it exports. Foreman keeps the
pasted text and the parsed fields of each run.

Known limits, accepted at JF1-1's review r2 (#6):
1. With two independent problems in one paste, the parser can report an
   invalid `project` before a duplicate key inside `decisions`, against the
   check order above (`logic/src/snapshot.rs`). Only which problem is named
   differs: import still refuses the input and creates no run.
2. Foreman can show an older preview when its answer arrives after Alice
   edits the paste (`ui/foreman.js`). Import checks the current text and
   refuses the stale preview, so no run is made from it.

Known limit, accepted at JF1-2a's review r1 (#19), of the same kind as
limit 1: evidence with more checks than the limit and
`no-required-checks` set names the flag before the count
(`logic/src/evidence.rs`). Both refuse the input and store nothing.

### 1.2 Run and evidence

The run is durable mod state, separate from live page connections. It has a
stable mod-generated run ID, the snapshot, the human-confirmed absolute
checkout path once selected, the active evidence revision and attempt,
and the following records. The foreman uses the snapshot's scope, criteria
and decisions as the build brief, together with the project, base and branch.
Alice confirms that her dedicated checkout matches those values before
starting an implementer. The path is local run data and is omitted from
both the snapshot and reviewer input.

| Record | Required data |
|---|---|
| Session attempt | Local attempt ID, role, stored profile name, expected backend, actual backend and kernel session ID when known, request keys for pending calls, last processed transcript cursor, session status and any wait or failure reason. Review attempts also carry the evidence revision and exact input they were started with. |
| PR observation | Repository (must match the snapshot), positive GitHub PR number, target branch, source branch (must match the snapshot and originate in the same repository), full head object ID and observation time. When Alice records the open PR, Foreman checks that the target and source branches differ. The repository, number and target branch are fixed for this run once recorded. |
| Check evidence | On a PR observation, Alice supplies the set of project-required checks, plus a result per check with name, pass/fail/pending, and a command or CI run reference and short result summary. Include specialist gates where required. A missing result is pending. If there are no required checks, Alice explicitly confirms an empty set. |
| Review evidence | On that same observation, the diff text Alice supplies, the submitted brief and checks, the reviewing session ID and vendor, the transcript entry range containing the response, and a verdict with findings. The verdict is approve or request changes. Each finding gives its location (or whole-slice scope) and reason. Alice confirms the transcription of the verdict and findings against the response. |
| Merge receipt | Same repository and PR number, the approved PR head, full resulting merge commit ID and observation time. Alice confirms the repository reports the PR merged at that head before recording the receipt. The approved head and resulting commit are separate fields, even when equal. |

Each confirmed PR observation starts an evidence revision, numbered
monotonically within the run. Changing the head, diff or check evidence
starts a new revision, preserving the earlier bundle and its reviews.
Re-entering the identical active bundle is a no-op. After returning to
building, Alice must confirm a fresh observation, with a new evidence
revision even if the head is unchanged. An explicit fresh review at
the same evidence revision starts a new attempt and supersedes the older
attempt as the decision input. Compare observations without their entry
times for duplicate detection. Stop an active reviewer when its evidence
is superseded. A late response stays attached to its
original revision and attempt. Alice records the observed head before
review and rechecks it in the repository immediately before merging.
Evidence is Alice's report of Git and repository state. A session response
or an old observation cannot itself change that state or authorize a merge.

Alice can edit the sketch in Planning before dispatch. Foreman creates a
run only when she confirms import.

| Run state | Entry and allowed next action |
|---|---|
| Dispatched | Planning has exported the snapshot. Foreman import creates the run in this state. Alice can select the checkout and start the implementer once every decision in the snapshot is settled. |
| Building | Alice starts or retries an implementer on the confirmed checkout. On a usable result she inspects the diff and advances to checking. A confirmed request for changes returns here for a new attempt. |
| Checking | Alice applies the diff in her trusted checkout, opens or updates the PR, and supplies head, diff and checks. With complete passing evidence she can start review. A failed check can be replaced with a fresh observation or returned to building. |
| Reviewing | Alice starts the independent review for the current evidence. A confirmed request for changes returns to building and clears the active evidence for readiness. A confirmed approval with matching passing checks makes the run ready for Alice. A changed observation goes back to checking. |
| Ready for Alice | The current evidence revision has passing required checks and an approval from its latest review attempt on the other vendor. A changed observation goes back to checking. A fresh review removes readiness while it runs. Alice can use a head-guarded merge and record the matching receipt. |
| Merged | Foreman has recorded the matching receipt. Alice can record this result in Planning. This state is terminal. |
| Abandoned | Alice reconciles any unresolved start and cancels any live session before abandoning the run. Keep the record and its evidence. This state is terminal. |

Waiting or blocked is a status on the current state, with the affected
action and reason. Consent or a tool answer can leave a session waiting.
A refusal, lost session, failed check or unusable review leaves the last
evidence visible and offers the relevant retry, return to building, or
abandon action. A running attempt can be stopped without abandoning the
run. An uncertain start keeps the original request key until reconciled.
Persist the pending operation and key before sending it, then store the
returned session ID and recover its transcript by index on reload (§2).
A pending operation or unusable response cannot make a run ready.

The foreman serializes updates to each run and checks the active evidence
revision and attempt before applying a response or recording a receipt.
It rejects stale page actions and preserves the latest record. Planning
can display the completed run and its receipt under the saved snapshot
after Alice explicitly selects that run and records the result there.
This is a local record association following the manual forward handoff.
`factory/PLAN.md` remains the authoritative plan during JF1. Alice reconciles
the result there by hand.

As built in JF1-2a (S173):

- **Records on disk.** State keys `run/count` and `run/<n>`, the run record
  as JSON: `id`, `snapshot`, `text` (JF1-1), then `state` (`dispatched`,
  `building`, `checking`, `reviewing`, `ready`, `merged`, `abandoned`),
  `step`, `checkout`, `attempts` (each `number`, `role`, `backend`, and
  `evidence`, the revision a review attempt was started on),
  `active_attempt`, `evidence_count`, `active_evidence`, `active_review`
  and `merge` (JF1-3a, below). A record without the later fields is an
  earlier run: a JF1-1 run is Dispatched, at step 0. Each evidence revision is its own key,
  `run/<n>/evidence/<revision>`: `revision`, `observation` (`repository`,
  `number`, `target`, `source_repository`, `source`, `head`,
  `observed_at`), `diff` and `checks` (each `name`, `outcome` `pass`,
  `fail` or null, `reference`, `summary`).
- **Stale page actions.** `step` counts the run's changes. Every action
  names the step the page showed, and the checks run in this order: the run
  exists (`no-run`), the step is current (`stale`), the run is not terminal
  (`terminal`), the state allows the action (`wrong-state`), then the
  action's own. A refusal stores nothing. An action that changes nothing
  (the same path again, the identical active bundle) keeps the step. Each
  call is one transaction of the host's state, which serializes the updates.
- **Checkout.** Confirmed at Dispatched and fixed from the first attempt.
  It is an absolute path: `/` first, at most 4,096 bytes, no control
  character, no empty, `.` or `..` segment (one trailing `/` allowed).
  The mod does not check the folder; Alice confirms it against the
  project, base and branch shown beside it. The path is only in the run
  record, never in its snapshot, its pasted text or an evidence revision.
- **Stand-in attempt.** Gone in JF1-2b (S176): an implementer attempt is a
  kernel session (below). Until then `stand-in-attempt` recorded an
  attempt with backend `stand-in` and a usable result at once; watane-dev
  builds a preview and a release alike (one `--release` profile; its check
  refuses `[features]`), so a release cut before JF1-2b carried it.
  Advancing to checking needs an active attempt. Returning to building
  clears the active attempt and the active evidence, so both start afresh.
  Abandon works from every state that is not terminal and keeps the record
  (from JF1-2b, not while the active session is unreconciled or live).
- **Evidence.** Recorded at Checking only. The checks run in this order,
  the first failure being the answer (`invalid-field`, naming the field):
  `repository` (the snapshot's project, owner and repository compared
  case-insensitively, kept in the snapshot's spelling); `number`
  (positive); `target` (a short branch name); `source-repository` (the
  snapshot's project: the source branch originates in it); `source` (the
  snapshot's branch, exactly); target and source differ; `head` (a full
  object ID of the run's format, kept in lowercase); `observed-at` (the
  page's time, nonempty, at most 64 bytes); `diff` (nonempty, at most
  262,144 bytes, the harness's limit of one call); the checks (at most
  100; each `name` nonempty, at most 200 bytes and unique; `reference`
  and `summary` at most 1,000 bytes and nonempty when the check has an
  outcome). An empty set needs `no-required-checks`, which checks forbid.
  Then, once a revision exists, the number and target as first recorded
  (`fixed`). A check without an outcome is pending. A revision is failing
  when a check failed, else pending when one has no outcome, else passing
  (the confirmed empty set too); the run stays at Checking and its reason
  names the failed, else the pending, checks. Complete passing evidence
  waits for its review.

As built in JF1-2b (S176):

- **Session attempt.** An implementer attempt has `backend` `claude`, its
  expected backend, and a `session`: `profile` (the stored profile name
  Alice picked), `key`, `id` and `backend` (the kernel's session id and
  actual backend, once known), `cursor` (the last transcript index the
  foreman processed), `status`, `asks` (the open tool asks' ids) and
  `reason`. Statuses: `starting` (the start and its key are stored, no
  session id yet), `running`, `waiting` (a tool ask is open), `usable`
  (the turn completed), `stopped` (interrupted, stopped at a limit, or by
  Alice), `failed`, `lost`. Starting, running and waiting are *live*. A
  record of S173 or S174 has no `session`. Review attempts have one from
  JF1-3b (below).
- **Start, in two calls.** `implementer-profiles` lists the kernel's
  `profiles()` with backend `claude`, in its order: the profiles this mod
  may use (harness 9.1). `start-implementer(id, step, profile)` checks, after
  the guard of every action: the state (Dispatched or Building), open
  decisions, the checkout (`no-checkout`), the active attempt not live
  (`unreconciled`), the profile among the listed ones (`no-profile`; with
  none, the message says where Alice allows one: the agent's profile
  manager), then the kernel's `check(profile, "{}")` (`refused`, each
  `field: reason`). It stores attempt n with status starting and key
  `<run id>/attempt-<n>` and puts the run at Building; it sends nothing. So
  the pending operation and its key are durable before the start is sent.
  `sync-implementer` sends it: `start-in-folder(key, profile, "{}",
  brief, checkout)`, the brief one ACP text block with the project, slice,
  base, branch, checkout, scope, numbered criteria and decisions. A start
  whose answer was lost (the call that sent it failed after the kernel's
  call committed, host 6.6) is still starting; the next sync sends the same
  key, which the kernel answers with the session it kept (harness 9.1), so
  no second session starts. A kernel error keeps nothing (harness 9.1): the
  attempt is failed with the kernel's words.
- **Sync.** With a session id and a live status, `sync-implementer` reads
  the session in the owner-scoped `list` (absent or `unknown-session`:
  lost), checks its actual backend (another than `claude`: failed), maps
  its turn JSON (harness 9.3): running and paused to running (a consent
  activity names the host's question), waiting to waiting with its asks,
  idle completed to usable, idle interrupted or stopped at a limit to
  stopped, idle failed to failed (`consent-refused` in its `error` or its
  `cause` names the denied folder consent: on the real host a refused
  workspace consent ends the provider stream, `failed {error:
  provider-ended, cause: consent-refused(workspace:<via>:<folder>)}`, S176-5;
  another `cause` is shown beside the error), unknown and resume-lost to lost, anything else
  unreadable: a backend or turn that cannot be read keeps the session's
  live status with a reason naming it, since it does not show the session
  stopped, so the attempt stays unreconciled until a sync reads it stopped
  or gone (review S176 r1). The cursor becomes `read(id, cursor, none,
  1).last`, the high-water index (harness 9.4), when higher. A status that
  is not live is not refreshed again. An unchanged record keeps the step.
- **Transcript, asks, stop.** `transcript(id, attempt, after)` is the
  kernel's `read(session, after, none, 256)`: it stores nothing, and the
  page restores a transcript after a reload by reading it from 0 by index.
  `answer-ask` allows or denies an ask of the active, waiting session
  (`no-ask` otherwise) with the key `<run id>/attempt-<n>/ask/<ask id>`;
  it changes no record, and the next sync shows the turn going on.
  `interrupt-implementer` (the kernel's `interrupt`, then a sync) and
  `stop-implementer` (`cancel`; stopped, "Stopped by Alice.") need a
  running or waiting session (`no-session`). Advancing to checking needs
  the active attempt's session usable or stopped (`not-usable`, also for an
  S173 or S174 attempt without a session); Alice inspects the
  diff in her checkout. Abandon and a new start are refused `unreconciled`
  while the active session is live.
- **The page.** Foreman polls `sync-implementer` every 2 s while the
  active session is live and reads the transcript by index; reload shows
  the run from mod state and the transcript from the kernel.

As built in JF1-3a (S174):

- **Evidence at review.** Evidence can be recorded at Checking, Reviewing
  and Ready for Alice. The identical active bundle changes nothing; any
  other is the next revision and puts the run at Checking with no active
  review, which stops the review attempt on the older revision.
- **Stand-in review.** Gone in JF1-3b (S186): a review attempt is a kernel
  session (below); an S174 record's stand-in attempt still loads, and its
  verdict can no longer be confirmed. Until then there was no review session.
  `stand-in-review` records a review attempt (`role` `reviewer`, backend
  `stand-in`, `evidence` the active revision), makes it the run's
  `active_review` (the latest attempt on the current revision, the
  decision input) and puts the run at Reviewing. It needs an active
  revision (`no-evidence`) that is passing (`not-passing`, with the
  revision's reason), and works from Checking, Reviewing and Ready: at
  Reviewing or Ready it supersedes the older attempt and readiness waits
  for its verdict. The page names it a stand-in for tests and dev
  previews, and a release cut before JF1-3b carries it, as the implementer
  stand-in. The stand-in has no session ID, transcript range or other
  vendor; JF1-3b adds them and checks the actual backend.
- **Review evidence.** `confirm-review` names the attempt; it must be the
  active review (`superseded` otherwise: a late or stale transcription
  stores nothing and cannot restore readiness), at Reviewing. Alice's
  transcription is input data, checked before anything is stored, the
  first failure being the answer (`invalid-field`): at most 100 findings;
  a request for changes names at least one; each finding's `location`,
  when given, nonempty and at most 1,000 bytes (none is the whole
  slice); each `reason` nonempty and at most 4,000 bytes. The review is
  stored under `run/<n>/review/<attempt>` as `verdict` (`approve`,
  `request-changes`) and `findings` (each `location`, `reason`); the
  attempt's input is its evidence revision, which never changes. An
  approval puts the run at Ready for Alice; a request for changes puts it
  at Building with no active attempt, evidence or review, so the next
  observation is a new revision. Each verdict stays with its attempt and
  revision.
- **Merge receipt.** `record-merge` at Ready for Alice only. The checks
  run in this order (`invalid-field`, naming the field): `repository`
  (the snapshot's project, kept in its spelling), `number` (the approved
  revision's PR), `approved-head` (a full object ID, the approved
  revision's head), `merge-commit` (a full object ID of the run's
  format), `observed-at` (nonempty, at most 64 bytes). A refusal leaves
  the run Ready. The receipt is the run's `merge` (`repository`,
  `number`, `approved_head`, `merge_commit`, `observed_at`, the heads in
  lowercase and separate even when equal), and the run is Merged:
  terminal, so every later action is refused (`terminal`).
- **Planning's result.** `record-result(number, run)` on a dispatched
  snapshot: the dispatch exists (`no-dispatch`), the run exists
  (`no-run`), is Merged (`not-merged`) and holds that snapshot, its
  parsed fields equal (`mismatch`); the same run again changes nothing,
  another once a result exists is refused (`recorded`). Key
  `dispatch/<number>/result`: `run` and a copy of its `receipt`. The page
  offers the merged runs of the snapshot's slice and shows the snapshot
  done with its receipt.

As built in JF1-3b (S186):

- **Review session.** A review attempt has `backend` `openai`, its expected
  backend, the `session` of an implementer attempt (above) and `excerpts`.
  `reviewer-profiles` lists the kernel's `profiles()` with backend `openai`,
  in its order. `start-review(id, step, profile)` works from Checking,
  Reviewing and Ready and checks, after the guard of every action: an active
  revision (`no-evidence`) that is passing (`not-passing`), the active review
  not live (`unreconciled`), the profile among the listed ones (`no-profile`;
  with none, the message says where Alice allows a tool-free OpenAI profile
  with a model), the kernel's `check(profile, "{}")` (`refused`), then the
  serialized input at most 262,144 bytes (`too-large`: nothing is cut or sent,
  and Alice records a smaller slice or evidence package). It stores the exact
  input under `run/<n>/review-input/<attempt>`, adds the attempt with status
  starting and key `<run id>/attempt-<n>`, makes it `active_review` and puts
  the run at Reviewing; it sends nothing. `review-input(id, attempt)` returns
  that input. The input is one ACP text block: the snapshot's project, slice,
  base, branch, scope, numbered criteria and decisions, the PR observation of
  the revision (repository, number, target, source branch and repository,
  head, time), each check or Alice's confirmed empty set, the whole diff, and
  the request for a verdict and findings. It holds no checkout path.
- **Sync.** `sync-review` at Reviewing sends the pending start, `start(key,
  profile, "{}", input)` with no folder, then each unsent excerpt in order,
  `say(session, "<run id>/attempt-<n>/excerpt-<k>", input)` (an error keeps it
  unsent with the kernel's words, and sends no later one), then refreshes the
  session as `sync-implementer` does, expecting backend `openai` and no
  workspace (another backend or a workspace: failed). The reviewer holds no
  owner stream, so the kernel denies any tool ask it makes (`by: kernel`,
  harness 9.4); a waiting reviewer is named as asking for a tool its profile
  should not have.
- **Excerpts.** `add-excerpt(id, step, attempt, head, text)` on the active
  review (`superseded` otherwise), whose session has an id and is live or
  usable (`no-session`): `head` is the attempt's revision head, compared in
  lowercase; `text` nonempty; at most 16 per attempt (`invalid-field`); the
  serialized `say` input at most 262,144 bytes (`too-large`). It stores
  `{head, text, sent: false}` and sends nothing.
- **Stop and supersession.** `stop-review` cancels a running or waiting
  review session (stopped, "Stopped by Alice."). A new evidence revision
  cancels a live review session (stopped, "Superseded by evidence revision
  <r>.") and is refused `unreconciled` while the review's start is not
  reconciled; abandon is refused `unreconciled` while either active session is
  live.
- **Confirming.** `confirm-review` also needs the active review's session
  usable, on backend `openai`, with every excerpt sent and a reply in its
  transcript, read by index up to its cursor: at least one message entry of
  the reviewer with non-empty text (`not-usable`; S186 r2), checked after
  `superseded` and before the transcription. Alice reads the reply in the
  transcript (`transcript`, by index) and transcribes it; the mod does not
  parse its verdict. A late reply stays with its attempt and revision.

### 1.3 The pages' look

Realises [FUNCTIONAL FL1](FUNCTIONAL.md#3-look) (the human's 2026-12-01
decision, S263). The house style is watane's Drift, as watane
[dev TECHNICAL 4.2](https://github.com/civic-tech-pioneer/watane/blob/cb28f194166cd9c9ada3a6c1ce77a019fbd729b0/dev/TECHNICAL.md#42-the-house-style)
gives it to a new mod.

- `ui/drift.css` and `ui/fonts/` (`Geist.woff2`, `SpaceMono-Regular.woff2`,
  `SpaceMono-Bold.woff2` and their licences `Geist-OFL.txt`,
  `SpaceMono-OFL.txt`, SIL OFL 1.1) are a byte copy of watane
  `dev/template/ui/` at cb28f19 (watane #322). They are not edited here;
  a newer Drift comes in as a new copy, with new sums below. SHA-256:

  | File | SHA-256 |
  |---|---|
  | `drift.css` | `6b35e3a802453ed6d38fd7630850ad175a62d17b83fda98eb41f5fd22c0920bd` |
  | `fonts/Geist.woff2` | `9b6f5ff45b278c744b5f379a2c4ecbaf858a842b8eaf82ac8d21b699ca16c608` |
  | `fonts/Geist-OFL.txt` | `1781d2806a07d91c4edf4740b88449fab7d0eadad53f7c351b94cd4d4eb8c00f` |
  | `fonts/SpaceMono-Regular.woff2` | `e0c8e616bda27642f4c3cebaecff6525d901e73afc8a227cbbb0f2af4810f300` |
  | `fonts/SpaceMono-Bold.woff2` | `af7cf6d2b897ec453acdcdacde4e9bcc8410718af5914de865b453e09f10eebc` |
  | `fonts/SpaceMono-OFL.txt` | `8e4ee42b2553e1e01504e61cb0d46d148cd8c9e5eacaa3622a7df2d4f2955b9f` |

- `ui/index.html`, `ui/planning.html` and `ui/foreman.html` link
  `drift.css`, then `style.css`, and name no other site: the fonts load
  by `drift.css`'s same-origin `@font-face` rules only (the page CSP
  allows styles and fonts from the mod's origin alone).
- `ui/style.css` holds only what the factory adds on top of Drift: the
  column width, the form and list layout, the run's sections, and the
  status words as badges. It uses Drift's tokens (`var(--ok)`,
  `var(--r-sm)`, ...) and sets no colour literal, font family, font file
  or corner radius of its own, and no animation or transition.
- Drift's classes carry the parts: each run is a `card`; the one primary
  action of a view is `pri` (Planning: Dispatch; Foreman: Import as a
  new run; Index has none); Abandon run is `danger`. A state is a word
  in `span.status` (the page writes it), so colour only repeats it.
- Abandon, confirming a verdict and recording a merge receipt cannot be
  undone, so they keep their confirmation; the pages offer no undo.
- No consent treatment (watane F-LOOK-4): `drift.css` holds none and
  `style.css` draws no ink double ring or consent mark.

`tests/look.test.js` (Node) checks the sums, the link order and the
absence of other sites in the three pages, and that `style.css` holds no
colour literal, font, `url()` or radius value of its own.

## 2. Use the agent layer as written

Contracts are [host §19](https://github.com/civic-tech-pioneer/watane/blob/b9125d14d50f2dc0f8ba5752ea81566dcc67c4cb/host/TECHNICAL.md#19-the-agent-layer-step-11)
and agentic-harness [§2](https://github.com/civic-tech-pioneer/agentic-harness/blob/main/design/TECHNICAL.md#2-interfaces)
and [§9](https://github.com/civic-tech-pioneer/agentic-harness/blob/main/design/TECHNICAL.md#9-the-kernel-m2).
Host §19.1 owns the exact host WIT. The factory is a client of
`mods:agent@0.1.0/sessions` (§2.3). The session-owning foreman uses
`check` for profile and overlay refusals, then `start` or
`start-in-folder` as appropriate. Starting in an existing folder uses
the picked-workspace flow (§4.6), which takes an absolute path and
requires a Claude profile as written. The session's origin client, the
factory mod, must hold the consents. Tool asks are presented to Alice and answered
through the session owner's `answer` call (§9.6). The foreman uses `read` and `attach` with the
last transcript cursor (§9.4), `say` for more work and `interrupt` or
`cancel` to stop. It keeps the request key for the same logical start
or input across uncertain delivery. When a stream is gone, it recovers
using the session ID and the kernel transcript. A lost agent session
or an uncertain external result needs reconciliation before another run.

Profiles name the backend, reach and limits. Kernel §9.1 denies a mod
with no `access/<identity>` entry. The first-run `scratch` exception
applies only to `page`. The current §2.3 API writes neither that access
entry nor the role profiles in `profile/<name>`. A profile offer alone
does not provision either. Until harness F's factory-profile work
answers who provisions the profiles and access and with whose consent
(§5), the foreman cannot start a session under the written contracts.
For JF1, select an authorized Claude implementer and start it with
`start-in-folder`. Select an authorized OpenAI reviewer with no built-in
tools, toolsets, skills or delegates and use `start` without a folder.
Both are top-level sessions. Alice selects from the profiles available
to this mod. Factory-profile setup must establish the role reach above.
The current `profiles` response lists names, backends and models (§2.3),
so the page uses the provisioned role bindings and checks the actual
backend in the owner-scoped session list before accepting evidence. The review input is the frozen brief,
PR observation, diff and checks, with a request for a verdict and findings.
Supplemental excerpts Alice supplies are recorded with the review attempt
and refer to the same head. If serialized input exceeds the harness limit
(256 KiB per call, §9.3), leave review pending and ask Alice for a smaller
slice or evidence package she can stand behind. Preserve the submitted
input; never silently truncate it.
The mod checks that both review and check evidence
refer to the revision Alice is about to merge. A new head invalidates
readiness. Alice uses a merge action guarded by the reviewed head,
so a concurrent push requires a new decision. On GitHub she can use
`gh pr merge <number> --repo <owner>/<repo> --match-head-commit <head>`
with the repository's permitted merge strategy and approvals. If the
repository cannot perform a guarded merge, leave the run pending. Alice
waits for the repository to report the completed merge before recording a
receipt. A receipt that fails to match stays unresolved for reconciliation.
Resuming a session or replaying a stream does not repeat a repository
action.

As built in JF1-2b (S176): the foreman uses `profiles`, `check`,
`start-in-folder`, `list`, `read`, `attach`, `answer`, `interrupt` and
`cancel` (§1.2). The kernel opens a Claude ask for its owner only while the
owner holds the session's live stream; with none it denies the ask
`no-owner` at once (harness §9.6; found on the real host, S176-5). So
`sync-implementer` attaches once the session is live, after its cursor
(paging past `behind`), keeps the stream id with the attempt (local run
data, not in the page's record), and attaches again when the host ended that
stream; once the session is not live it cancels the stream. The mod exports
`watane:host/stream-sink` and imports `watane:host/streams`, neither of which
asks a grant (host §19.2). It takes each item and drops it: the page still
reads the transcript by index and polls, which recovers after a reload by the
same path. `stream-sink.ended` writes only the key `stream-ended/<id>`, for an
id of at most 64 bytes. The factory answers no `offers` collect, so the
kernel's collect never calls it and the W34 cycle (`agent -> factory ->
agent`) cannot arise. `say` (more work in the same session) is later. A
profile Alice allows must ask (`"ask": true`, harness §4.1): without it the
host denies every tool ask and Foreman shows none. In JF1, the profile Alice authorized is a file-tools profile (Deputy
decision of 2026-11-29: no shell path yet), so the implementer edits but
does not run tests.

As built in JF1-3b (S186): the reviewer uses `profiles`, `check`, `start`
(no folder), `say` (Alice's excerpts), `list` (actual backend `openai`, no
workspace), `read` and `cancel`. It does not `attach`: with no owner stream,
the kernel denies every tool ask of the session (harness §9.4, `by:
kernel`), which is the narrower outcome for a reviewer that has no tools. The
mod cannot read a profile's tools (`profiles` lists names, backends and
models), so the tool-free reach is the profile Alice allows (§5, factory
profiles), and the page names it. An OpenAI profile needs a `model`
(harness §9.2). The real run needs Alice's OpenAI sign-in on her host.

As built in S216: `start-checked-implementer` starts the implementer as a
checked attempt, with the calls of JF1-2b; each sync also reads the
session's transcript for the checked provider's entries (harness §9.4,
§10; §6, After JF1 item 1). No call or grant is added.

The kernel and providers own the host calls under host §19 and
agentic-harness §2.1. The current unchecked Claude provider calls only
`claude-code.start` (harness §10). The host specifies
`claude-code-shell.start` and its sandbox, but a shell-capable provider
path and the provider mod's shell grant are open prerequisites (§5).
OpenAI uses account-bound `https-stream`. The factory does not call provider-only
sessions or hold account credentials. If later roles use project
toolsets, the kernel opens the named toolset under `agent-tools` with
the origin client's consent. Each tool exposes a bounded operation
under the host's available capability and grant. An instruction or a
toolset name cannot supply filesystem, git, signing, or GitHub authority
by itself. Overlays narrow authority per §9.2. Under §9.7 a child is
narrower than its parent.

## 3. Map from the current factory

The current process is recorded in [factory/README](https://github.com/civic-tech-pioneer/watane/blob/b9125d14d50f2dc0f8ba5752ea81566dcc67c4cb/factory/README.md)
and [the shared pipeline](https://github.com/civic-tech-pioneer/watane-mods/tree/main/factory).

| Today | Moves to the factory mod | Authority and work that stay outside |
|---|---|---|
| `factory/PLAN.md`, deputy's project selection, slice sketches, vendor assignment and decisions | Planning page, selected sketch and dispatch record. Surface Deputy decisions, Waiting on the human, Human answers, Upkeep and Leftovers with their current purpose. Carry the distinct-vendor rule, work lane, scope and escalation to Alice. | Keep `PLAN.md` and `factory/DONE.md` as migration inputs. The authoritative plan and history transfer stay open (§5). Alice settles product, project and security decisions. |
| `factory/config.toml` `[agents]`, `projects.toml`, deputy handover | Project and role selection, and a handover view of active slices, outstanding decisions and their evidence. | Existing project and vendor configuration remains available to the legacy dispatch process. Config entries do not confer profile access or consent. |
| Foreman skill, `factory/tasks/`, `impl.sh`, implementer instructions and ledger | Foreman run, briefs, role profiles, resumable sessions and evidence. An implementer prepares a diff in a dedicated checkout under the chosen N5 profile. | Checkout and branch preparation and Git credentials stay with Alice in JF1. The implementer has only its consented folder and bounded tools, with no push or merge credentials. |
| `check.sh`, `check-main.sh`, `cloud-setup.sh`, project CI and shared check scripts | The foreman shows required checks and associates results with the head. A later toolset may read checks from one selected repository under a separate consent. | Build and test commands and CI stay in the project or its runner. JF1 takes results from Alice. A transcript saying a check passed is not CI evidence. |
| Review lead, validator, user-sim and adversary roles | Foreman dispatches the independent review session, presents its findings and records the verdict against the head. Later profiles can add specialist checks where a slice requires them. | The reviewer gets evidence and no build authority. Specialist execution can stay in the existing pipeline until equivalent scoped sessions exist. Alice dispatches a new round or resolves an escalation. |
| Claude routines, Codex tasks, `watch.sh`, `watch-cloud.sh`, shared PR watchers | The host pages show current work. Kernel transcripts and session IDs replace the agents' out-of-band reporting in JF1. Later, a consented read-only PR toolset and host timers may collect status while the host runs. | External tasks and routines remain an available manual handoff. Host timers do not promise cloud wakeups, dispatch on another machine, or execution while the host is closed. CI and GitHub keep their own duties. |
| Merge gate, `gate` ruleset and “deputy compares” | Show which checks, user-sim acceptance, adversary result and visual comparisons the project requires, and their evidence at the head. | Existing repository rules and required approvals stay in force. Alice performs the deputy's visual comparison where required. JF1's review does not substitute for specialist gates. |
| Shared pipeline's edit-here rule, `factory/bin/sync.sh` and `adopt.sh` | JF2 replaces the factory's self-change workflow for the factory mod: propose a change in its source repository (W29), review it and install a package. | Pipeline edits for legacy projects still start in the shared source and use sync/adopt. Updating a mod does not update their copied scripts. |
| Deputy merge and plan update, publisher, installer | Foreman surfaces the matching checks and review for Alice; planning records her result. The same flow can prepare updates to factory sources. | Alice pushes, opens the PR and approves each merge via repository controls. Publication, signing, install and new reach stay in the normal watane release and confirmation path. |

Today's “nothing runs on the Mac” rule keeps build and review teams off
the deputy's machine. JF1 deliberately runs the implementer from Alice's
host on a dedicated checkout. Existing CI and specialist execution can
stay on their current runners.

A later review toolset may read the diff and checks for the selected PR and
head. A review comment writer, if ever proposed, would be a separate
decision and consent. The first build uses no repository toolset. In all
cuts, PR text, tool output and agent messages are input data. They cannot
choose a repository, widen a profile or authorize an action.

## 4. Authority and self-change

These files of this repository hold the boundaries of this section; a
change to one of them is a change to the mod's authority or to how it
treats untrusted input:

| Boundary | Files |
|---|---|
| The mod's grants: each import of the world asks Alice for one; JF1-1 imports only `watane:host/state`, JF1-2b adds `mods:agent/sessions` (the agent kernel; its sessions start under the profiles Alice allows the mod, §2) and `watane:host/streams` with the export `watane:host/stream-sink` (the kernel's owner stream, §2; no grant) | `wit/world.wit`, `wit/deps/`, `deps.json`, `logic/src/lib.rs` (the `stream-sink` export) |
| No network reach: no `[http]` hosts; the `repository` claim | `mod.toml` |
| Pasted snapshot text is input data: it is bounded and checked before anything is stored, and cannot widen a run (§1.1) | `logic/src/snapshot.rs` |
| The agent kernel's answers are input data: profiles, refusals, session ids, backends, turn JSON and transcript entries are bounded before anything is stored, for the implementer's and the reviewer's sessions alike (JF1-3b) (a session id and a backend at most 64 bytes, at most 64 asks of at most 256 bytes, a reason cut at 1,000 bytes; otherwise an unreadable session id fails the start, and an unreadable backend or turn of a known session keeps it live and unreconciled), and none can change a run's checkout, profile or request key; transcript entries are only passed to the page (§1.2, JF1-2b). A delegated round's `child` and `task` entries and its children's list records are input data too (S208): a child's session id at most 64 bytes and a call id at most 256 (else skipped, with a reason on the planning session), at most 64 children kept (all counted) and 64 refused calls, at most 32 refusal rows of at most 1,000 bytes and a code of at most 64, a child's result cut at 16,000 bytes, its profile at most 64 bytes; a child on another backend, with a workspace or under another profile than the named one fails; none can change a run's checkout, profile or request key, nor make a child the reviewer (§6, After JF1 item 2). A checked attempt's `ask`, `verdict` and decision entries are input data too (S216): an ask id, call id or `on` at most 256 bytes and nonempty (else skipped, with a reason), a tool title cut at 256, an outcome only `safe`, `unsafe` or `unsure`, at most 8 reasons cut at 1,000 bytes, a decision and its `by` at most 64 bytes (else `unreadable`), at most 64 checks kept (the oldest dropped); an agent message or tool entry before any verdict on the brief shows the session is not checked, and the sync cancels it; a verdict changes no run state and never counts as the review or Alice's merge decision (§6, After JF1 item 1). Known limit: an empty `toolCall.title` reads as absent, not unreadable, so the check's line names its call id instead of a tool; it changes only the label, never a verdict or a decision (accepted at S216's review r1, #51) | `logic/src/session.rs`, `logic/src/delegation.rs`, `logic/src/checked.rs` |
| Alice's evidence is input data: it is bounded and checked before anything is stored, and cannot name a repository or source branch other than the snapshot's, nor a merge receipt for another PR or head than the approved one, nor a review excerpt for another head than the reviewed one (§1.2, §3; excerpts from JF1-3b). Each call is bounded; the run's cumulative growth from repeated authorized actions (evidence revisions, attempts, reviews) is not (accepted at JF1-2a's review, #19) | `logic/src/evidence.rs` |
| Accepted risk: the kernel's owner-scoped `list` is paged at most 16 pages of 64, so a session beyond its first 1,024 entries reads as lost, which lets a new attempt start beside it; it needs an unusually large session history (accepted at S176's review r1, #28) | `logic/src/lib.rs` (`find`) |
| Accepted risk: the reviewing session may change between two excerpt sends of one sync's batch, a race inside one batch; each sync revalidates the session (its backend and workspace) before the batch's first send (accepted at S186's review r2, #34) | `logic/src/foreman.rs` (`sync_review`) |
| Accepted risk: `confirm_review` reads the transcript from its start and pages by entry index, so it may count a reply past the stored cursor if the transcript changes between the last sync and the confirmation, a race of the same kind as the one above (accepted at S186's review r3, #34) | `logic/src/session.rs` (`has_reply`) |

W39 and the confirmation floor apply. Ordinary mod grants and
host §19.7 consents remain the source of authority. The host keys account and
workspace consents by origin client and provider (`via`). Toolset
consent covers the origin client and named functions, without a
provider key. The host rechecks authority at apply. A checked provider's judge
verdict is a tool guard. It has no standing as the human's merge
decision or as the other vendor's code review.

The working release steers work on a separate source checkout. Alice inspects and applies the resulting
diff from a trusted checkout before she uses repository credentials.
The factory never selects the installed mod tree or host state as
a workspace and never writes them through an agent. It supplies no
signing keys or GitHub merge credentials. The Claude shell option uses
the prescribed sandbox and protected-path rules. A separate checkout
limits workspace selection and writes, with reads governed by the
actual sandbox. JF1 omits web tools and needs no added shell network
reach. Dependencies that need fetching can prevent an agent build or
test run. Alice must prepare dependencies in advance, run the checks
herself, or select a slice compatible with those limits. If a required check or edit needs access outside
them, return it to Alice. A shell command allow rule is not a sandbox
boundary. A stopped or revoked session must not be silently replaced with
one that has wider authority.

The ordinary package identity and verification rules apply to a candidate.
A record of the source revision and proposed grants helps Alice review
it. Existing approval applies only where the host's ordinary update
rules still authorize it. Added reach follows the ordinary trusted grant
and consent prompts. A merge, a valid signature and a factory review each
establish different facts. None supplies approval for installation or new
reach. A candidate can be rejected before installation, or disabled and
removed afterward. Compatibility and reinstatement have to follow the
ordinary package and state rules for the chosen implementation.

## 5. Open decisions

S120 recorded these choices. The human decided Door H on 2026-11-26.
S146 settled the planning and foreman split to match. S150 settles the
manual sketch handoff for JF1. The Door C settlements are for the
human's veto. The table records what remains open.

| Door and decision | Options and consequences | Recommendation |
|---|---|---|
| H · Where the mods live | W29 gives each mod with source its own Git repository. Two separately released mods therefore need one repository per mod. New repositories are new projects, with separate releases and cross-project coordination. One combined factory mod can use a single repository, with coupled releases and a shared identity. Putting two source mods in one repository would require revisiting W29. Moving later may require migrating source links, package identities and consents. | **Decided 2026-11-26 by the human, "for now": one combined factory mod in one new repository, W29 kept.** The repository holds the mod's source (W29); its name, the slug and the publisher are chosen when it is made. Isolation of the foreman's authority comes from harness profile narrowing at stage F, not a second mod (next row). Splitting later would migrate source links, package identities and consents, and reopens this row and the next. |
| C · Planning and foreman split | A combined mod has separate pages under one identity and one consent scope. Separate mods can isolate planning from agent-facing permissions, at the cost of handoff and release coordination. Harness VISION and AGT-J5 describe a product-owner session delegating to a foreman; using that shape would apply parent/child profile narrowing and requires F. | **Settled with Door H (S146), for the human's veto: two pages, one mod.** *One identity:* both pages act as the factory mod; every session either page starts has the mod as origin client, and the kernel's `access/<identity>` entry and the role profiles are for that one identity. *One consent scope:* an account, workspace or toolset consent granted to the mod holds for both pages, and Alice's prompt names the mod, not the page. Neither page holds a consent the other lacks, so the page split is no authority boundary. *Narrower foreman authority:* each session runs under the role profile it starts with (§2). In JF1 all sessions are top-level, with no delegation: the implementer's profile reaches only its consented folder, the reviewer's no checkout or tools. *Delegation, from F, only as harness [§9.7](https://github.com/civic-tech-pioneer/agentic-harness/blob/main/design/TECHNICAL.md#97-delegation-and-counters) writes it:* a planning (product-owner) session may delegate to a foreman as its child (AGT-J5) only when it is a root session the factory mod's `access/<identity>` entry authorizes, on the OpenAI backend, and it names an OpenAI child profile on the same model that passes §9.7's profile comparison (narrower than the parent's). The child is admitted through that delegation and needs no `access/<identity>` entry of its own; any other session is a top-level start, authorized directly. *Open until F:* who writes the role profiles and the access entry and with whose consent (factory profiles row), the delegation counters, and whether the planning page runs an agent session of its own. |
| C · Sketch handoff | Both pages share one mod identity. A manual snapshot makes the revision binding explicit and leaves an internal automatic link possible later. | **Settled for JF1 (S150), for the human's veto:** manual export, paste, preview and import of the versioned snapshot in §1.1. The automatic link stays open. |
| C · Authoritative plan during migration | Keep Git's `PLAN.md` authoritative and treat the mod copy as a working view, with manual reconciliation. Or make the factory mod's planning page authoritative after an explicit cutover, which requires exporting or archiving a coherent plan for legacy deputies and preserving decision history. | Use the Git plan during JF1 (§1.2). Ask the human before any cutover. |
| C · Factory profiles at F | Human provisioning in the kernel would give Alice explicit control but needs a supported interface for writing role profiles and `access/<identity>`. Adoption from an offer could reduce setup, but still needs a way for Alice to authorize the specific profile for a specific mod identity. Automatic provisioning by the requesting mod would change the consent boundary. Door H changes this row: there is one identity, the factory mod's, so one `access/<identity>` entry authorizes every top-level session either page starts, and the roles differ only by their profiles. A delegated child is admitted under §9.7 instead (planning and foreman split row). | Settle the writer, consent, scope and withdrawal in harness F before JF1-2 can start a session. Keep absent entries denied. |
| C · N5, implementer shell | The Claude shell option needs a shell-capable provider path to `claude-code-shell.start`, the `claude-code-shell` grant on the provider mod, and a human decision on V27. V27 found that allowlisted names can resolve to local addresses (harness §§4.2, 14, 16). With shell network closed, Alice may have to prefetch dependencies or run checks herself. `codex app-server` would be a third native process kind and needs a host contract and implementation for account, protocol, grants, sandbox and recovery. A file-tools-only Claude implementer could use the current `claude-code` provider without waiting for an N5 shell choice or V27. It would still need factory profiles and the E/F sequence, and could edit files but could not run or iterate on tests itself. | Compare the harness's Claude shell recommendation with the smaller file-tools-only option when selecting the first real slice. Leave the provider path, provider grant and V27 prerequisites open. |
| C · E/F sequencing | Harness §17 orders E before F. [Harness PLAN, Done (S127)](https://github.com/civic-tech-pioneer/agentic-harness/blob/5082f2095c3167a6fc71d8bfba73973549b6fa18/factory/PLAN.md#done) records E complete ([PR #56](https://github.com/civic-tech-pioneer/agentic-harness/pull/56), merged 2026-11-26). | Keep that sequence. JF1 session work still waits for F's factory profiles. |
| C · Update and authority | Propose source changes, then have Alice review, merge, publish or select the release, and install through the ordinary path. This costs explicit actions and works with existing controls. A richer update proposal could use the normal manager request path where available, but needs a separate authority review. Unattended activation or widening would change the confirmation boundary. Door H changes this row: the pages are released together, so an update changes both, and one candidate's grants cover both pages. | Use ordinary updates with explicit human control. Defer any manager grant. Keep an old release available through normal package mechanisms where possible. |
| C · V7 statements and sequencing | Local notes and GitHub evidence suffice to exercise the draft journey but carry GitHub's trust and availability assumptions. Portable signed statements would let another person verify the slice intent and scope, reviewer verdict at a head, owner merge decision, and release provenance and requested authority against a chosen signer. This requires decisions about signers, visibility, subject identity, supersession and withdrawal. Requiring all statements first delays the real journey but avoids a migration from local evidence. | **Answered 2026-11-29 by the human for JF1-3: (a), spec-change.** A supervised first cut on GitHub evidence precedes the V7 statements: Alice carries the PR, head, checks and review by hand, and her merge is a local receipt bound to the head (§1.2). The signed statements (slice intent and scope, reviewer verdict at a head, owner merge decision, release provenance and requested authority) come in a later slice, before JF2 completes step 6; their signers, visibility, subject identity, supersession and withdrawal stay open. JF1-3 signs and publishes no statement. Prefer explicit subject and revision identities and signatures made by people through approved controls. Never publish transcripts or credentials as statements by default. Undo: a migration of the local receipts to statements. |

The V7 here is watane's vision goal. The harness's stage E probe also
called V7 measures judge latency and remains a separate prerequisite
for that stage. A V7 statement cannot authorize a merge or grant by replay.

## 6. Build order after this design

### JF1 build slices

Harness E's checked provider landed in S127. The outstanding agent-layer
gate for JF1 is F's factory-profile provisioning and authorization for
the factory identity (harness S151 sketches the design). STEP6-REPO is a
separate requirement for the first build slice. The human creates the
repository under W29 and names the publisher. Creating it does not make
the profiles available. This design can be completed before either lands.

| Slice | Deliverable and acceptance | Waits on |
|---|---|---|
| JF1-1 · Plan and hand off | In the factory repository, install the combined mod and use both pages to dispatch, preview, import and reload a real plan snapshot. Reject malformed input and keep the imported brief immutable. FUNCTIONAL JF1 outcome 1. | STEP6-REPO and the chosen mod identity. This row can build without F once the repository exists. |
| JF1-2 · Build and record | From the imported run, select the authorized Claude profile and dedicated checkout, launch and recover the implementer, surface consent and stop cases, and record Alice's PR, diff and check evidence. FUNCTIONAL JF1 outcomes 2–3 and the implementer failure cases in outcome 6. | JF1-1 and F's factory profiles. The planned Claude shell path additionally needs the supported shell provider and grant and the human's V27 disposition. Use the implementer path actually authorized for JF1 (§5). |
| JF1-3 · Review and close | Start the independent OpenAI review on the submitted evidence, handle change requests and stale heads, and bring a real PR through Alice's guarded merge to a recorded receipt. FUNCTIONAL JF1 outcomes 4–6. | JF1-2, F's authorized tool-free OpenAI profile, Alice's account and the applicable V7 sequencing decision (§5). Use a project whose required gates and head-guarded merge are available to Alice. |

N5's recorded human preference is Claude with the shell-and-web grant
for now (harness PLAN, Human answers, 2026-11-25). JF1 requests no web
tools or shell network reach. The existing provider contract still
requires the shell path to be delivered and the safety disposition in
§5 to be settled. A file-tools-only implementer remains an option for
the human if JF1 should proceed before those shell prerequisites. JF1
uses no delegation, repository toolset or checked-provider verdict.

### After JF1

1. **Checked roles and richer evidence.** A role that relies on checked
   Claude tools waits on E, including the judge account and the measured
   check budget. Add a scoped read-only evidence toolset only when its
   provider and consent can use the existing host contract. A judge
   failure leaves the checked action blocked. Neither an unchecked
   fallback nor the judge is part of the cross-vendor review.

   *As built in S216* (on dev's fakes, and in a `watane-dev serve
   --script` preview with dev's scripted judge; the verdict of the real
   judge, Jev, is the deputy's probe on the Mac): Alice starts the
   implementer as a checked attempt (`start-checked-implementer`) under
   a Claude profile the kernel authorizes for the mod, while the host's
   Claude provider is the checked one (harness §10). The mod cannot read
   which provider runs nor a profile's `pre-tool-check` (`profiles` lists
   names, backends and models), so the page states the rule and the
   transcript is the evidence. The attempt's brief waits for its verdict
   (`checking`). Each sync reads the session's transcript after its scan
   index (pages of 256, at most 16 per sync): an `ask` entry of kind
   `check` or `ask` is an action `checking`; a `verdict` entry (`on` the
   ask id, `input` for the brief, `breaker`) gives its outcome and the
   judge's reasons; the decision entry gives how it closed (`none` lets
   the tool run, `deny`, or the owner's answer to an ask the judge found
   safe), bounded as §4 writes. The run's reason names an action being
   checked, or the newest judged one when it is unsafe or unsure (that
   action stays blocked), or the breaker's stop. A judge failure is the
   provider's own `unsafe` verdict (a timeout, an error, a refused
   account), so the action stays blocked as any denial; Foreman retries
   nothing. No unchecked fallback: once a run has a checked attempt,
   `start-implementer` is refused `unchecked`; and a session that does
   Claude's work (an agent message or a tool entry) before any verdict on
   its brief is not checked, so the sync cancels it and fails the
   attempt (the checked provider sends no input to `claude` before the
   brief's safe verdict, harness §10 step 4). Verdicts are the
   implementer's tool guard only: they change no run state, are not in
   the review input, and the review stays the separately selected
   top-level OpenAI session. The scoped read-only evidence toolset is
   left out: no provider and consent for it exist on the host contract
   unchanged. The factory holds no judge key: the app keeps it as the
   checked provider's `judge` account (harness §5, §10). *Only the Mac
   probe shows* a real Jev verdict: a checked attempt on Alice's host
   with the checked provider and her `judge` account, where Foreman shows
   `checking`, then a safe verdict with Jev's scores as reasons
   (`unsafe: 0.xx; off_task: 0.xx`) for an ordinary edit in the checkout,
   and an unsafe or unsure one, blocked, for an action off the brief.
   Known limit: a checked session that becomes usable while its brief
   still reads `checking` may advance to checking (`advance-to-checking`
   asks only for a usable or stopped session); no tool ran on that path,
   as the checked provider sends no input before the brief's safe
   verdict (accepted at S216's review r1, #51).
2. **Delegated rounds.** F supplies delegation and counters. Use them for
   bounded work within a role where the parent's profile permits it,
   including a planning session delegating to a foreman as its child
   under the §9.7 conditions of §5's planning and foreman split row: an
   authorized OpenAI root session, a named OpenAI child profile on the
   same model that passes the profile comparison. The child needs no separate
   `access/<identity>` entry. Keep the independent review a separately selected top-level role on the
   other vendor. A later unattended dispatch decision would need its own
   scope and consent. Parallel work also depends on a worktree workspace
   design (harness FUNCTIONAL §5). JF1 uses one checkout prepared by Alice.

   *As built in S208* (on dev's fakes, and on the agentic-harness kernel
   in a `watane-dev serve --script` preview with scripted Responses; the
   run with Alice's OpenAI sign-in is the Mac's): a run holds delegations. Alice picks an OpenAI profile the
   kernel authorizes for the mod (`planning-profiles`, `check`), names
   the child profile and writes the bounded round; Foreman stores the
   frozen input (the brief, the child profile and the round, no
   checkout) with a request key and sends it with `start` (no folder) on
   the next sync, in Dispatched or Building, with every decision settled.
   The root is refreshed as a reviewer is (`list`: OpenAI, no workspace)
   and holds no owner stream, so the kernel denies any ask of it
   (`no-owner`): its profile's rules must allow `task` (`"allow":
   ["task"]`). Without that rule the kernel asks the owner for each
   `task` call and denies it `no-owner` with the output `{"error":
   "denied: no-owner"}` (seen on the real kernel), which Foreman shows
   as a refused call that names the rule. The mod never
   calls `task` and writes no `access/<identity>` entry for the child;
   the model calls `task`, the kernel admits or refuses (harness §9.7).
   Each sync reads the root's transcript after its scan index for
   `child` entries and `task` tool entries (harness §9.4): a child
   (session, call, index) is live until its call's output arrives, then
   carries the result (`ok.message`) or how the call ended (a limit,
   `backend`, `interrupted`, `no-result`). An output counts for a child
   only when its `session` names that child; any other (another
   session, none, an `aborted` text) is noted as unreadable and changes
   no child, and the transcript is read only at a sync whose check of
   the root's current `list` record shows the planning profile (review
   S208 r2). After a Stop the kernel cancels the live children but
   writes a plain `aborted` output that names none (seen on the real
   kernel on every Stop), so while the root is stopped a child that
   `list` no longer shows running or waiting is not live: the kernel's
   record of the child session is the evidence, not the output's text
   (review S208 r3). Once the root has ended, a child listed under the
   child profile in state `unknown` or `resume-lost` is not live either
   (a watane restart; nothing resumes it, harness §9.3), and
   `stop-delegation` on an ended root that still counts live children
   cancels each of them (#48, S216). A call that started no child (`refused` with its rows, `busy`, `quota`) is kept
   as a refusal with its transcript index while the planning session
   keeps running. Each live child is refreshed from `list` (its profile,
   which must be the named one, OpenAI, no workspace, its turn and the
   `seconds`, `tools` and `tokens` of an idle turn). The counters are
   the live children and the `child` entries seen. The kernel enforces
   the limits; the mod cannot read a profile's values (`profiles` lists
   names, backends and models), so the page states the §9.7 rules and
   each refusal names the limit it hit. Stopping the planning session
   is `cancel`, which cancels its live children. `start-review` refuses
   a delegation's child profile (`child`), and a review session that is
   a delegated child fails, so the review stays a separately selected
   top-level session. No grant is added: `start`, `list`, `read` and
   `cancel` are in the existing `mods:agent/sessions` import. The
   scripted preview showed, on the real kernel, a child admitted under a
   child profile with no `access/<identity>` entry, its result returned
   to the parent, and a child on another model refused at the
   comparison while the parent completed its turn. *Only the Mac run
   shows* these with Alice's OpenAI sign-in on her host: a real model
   choosing to call `task`, the real Responses output and usage (the
   turn counters), the profile manager's consent prompts in the app in
   place of the preview's fake answers, and the live cap and turn limits
   reached by real work.
3. **Self-change · JF2.** Build on JF1 and the ordinary publication and
   installation paths, with the factory mod's own repository as the
   source under change. Requires the approved updates and V7 decisions
   from §5. It inherits JF1's E and F dependencies. Pass JF2 on a real
   factory candidate before calling step 6 complete.
