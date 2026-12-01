# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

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

## Sketched

### S265: design: signed statements (V7) and the interaction signature that travels with every call
A design slice (no code merged): the decisions JF2 needs (TECHNICAL 5, row "C · V7 statements and sequencing", and the approved-updates decisions), written as options with a recommendation each, so the human can veto them.
Question: what is a signed statement in watane (slice intent, verdict at a head, merge decision, release), who signs it with what key, and how does a person's interaction at the app carry a signature that propagates through every nested call and statement (the human, 2026-12-01), so a capability mod such as attitudes can store it without verifying it?
Outcomes (a write-up in the PR, checked by the deputy, no review round):
1. For each statement kind: its fields, signer, key and where it lives; what replaying it cannot authorize (TECHNICAL 5: "A V7 statement cannot authorize a merge or grant by replay").
2. The interaction signature: where it is minted (app or host), what it binds (person, mod page, call), how it rides nested calls (today the page origin is lost at the first hop, host TECHNICAL 6.6), and the field a mod receives; the smallest host change.
3. The approved-updates decision with its options.
4. Each choice marked Door C or H where costly to undo, with the cost to undo.
Touches: `design/` write-up only (watane-factory); reads watane `spec/` (V7), host TECHNICAL 6.6, attitudes TECHNICAL Q6 (attitudes#33).
Constraints: watane never carries statements between people (watane VISION, never). Mods do not verify the signature (the human). No code merged; throwaway probes allowed.
Builder claude (rule: next after codex), reviewer none (design slice).

## Done

## Deputy decisions

- 2026-11-29 (Deputy Rock, rung 1): JF1-2b needs no shell path. The factory starts its implementer under the Claude profile Alice authorized; with the host's shell run stubbed (watane host TECHNICAL 19.3, Q39/Q42) and V27 undecided, that is a file-tools profile today, which edits but cannot run tests. Clause: TECHNICAL 6 row JF1-2 ("use the implementer path actually authorized") and 5 row N5 (file-tools-only "could use the current claude-code provider without waiting"). Undo: require a shell profile in Foreman once the shell path lands.

- 2026-11-28 (Deputy Scissors): JF1-1 merged with user-sim `not run (environment)`: neither cloud can run watane's real host (#7); the builder's Chromium checks of all four outcomes on `watane-dev serve`, the reviewer's validators and adversary HELD, and CI's macOS gate stand in. Clause: deputy skill 6.1 (outcomes checked on the real programs). Undo: a user-sim run of JF1-1 once a cloud can run the host (#7).

## Human answers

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
