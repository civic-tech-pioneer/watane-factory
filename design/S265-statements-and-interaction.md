# S265 · Signed statements (V7) and the interaction signature

A design slice. Nothing here is merged as code. Each choice has options and a
recommendation, and the human can veto any of them. Section 5 marks each costly choice
as Door C or Door H and gives its cost to undo. The deputy reads this file and carries
the accepted parts into `spec/TECHNICAL.md` §5 and into watane and attitudes.

**Sources** (read only, pinned): watane `main` at
[ab12dc0](https://github.com/civic-tech-pioneer/watane/tree/ab12dc078f094c17d8aee74dd25c0101b5285b3f)
(`spec/VISION.md` V7; `spec/TECHNICAL.md` §§4–7 with W13, W15, W33, W35, W39; `host/TECHNICAL.md`
§§2.3, 6.5, 6.6, 8.2, 12.1 and 19 Terms; `dist/TECHNICAL.md` §4.1; `pkg/TECHNICAL.md` §7;
the host's `src/runtime/call.rs`). Attitudes `design/TECHNICAL.md` §§3, 7, 8 and 9 on `main`, and
[attitudes#33](https://github.com/civic-tech-pioneer/attitudes/pull/33) at head
`1f81a48` (open, not merged at the time of reading), which adds Q6, F-AGT-6 and the A3
sentence. This repository's `spec/` §§1.1, 1.2, 4 and 5.

**Constraints** (the human): watane never carries statements between people (V7, never).
Mods do not verify the signature. They only make room for it to propagate.
Further constraints from the sources: only `dist` signs with the participant key, and
only after a confirmation in the app (W13). No mod or agent signs, answers a consent or
reaches the identity (W35, W39). A V7 statement cannot authorize a merge or a grant by
replay (§5). Transcripts and credentials are never published as statements by default (§5).
Mods have only `serde`, `serde_json` and `wit-bindgen`, so they can make JSON and
cannot make CBOR or check a signature.

## 0. Recommendations at a glance

| # | Choice | Recommendation | Door |
|---|---|---|---|
| R1 | What a statement is | A JSON body that a mod writes and the participant's key signs, after the participant confirms it in the app, over domain-separated bytes. A statement is evidence and never a credential (§1) | H |
| R2 | Who signs, with what key | The participant, with the identity key. The host signs through a new **sign request** that the app's consent view decides, the way it decides manage requests. This amends W13 (§1.3) | H |
| R3 | Where statements live | In the factory's store, exported as files that Alice pushes with her own git to a `watane-statements` branch of the project. watane never carries them (§1.4) | C |
| R4 | Who signs a reviewer's verdict | Alice, as a witness. The verdict keeps the agent's labelled voice, as in attitudes Q2's default (§1.2) | C |
| R5 | Release provenance | The existing watane `release` statement stays as it is. A factory `release-source` statement links it to the merge (§1.2) | C |
| R6 | Where the interaction record is minted | In the **host**, once per top-level chain, where every page, agent and app call enters (§2.1) | C |
| R7 | What it binds | The home's identity key, the source (page, agent or app), the origin client, the page connection, the top-level function, a hash of its arguments, the time and a random id (§2.2) | H (format) |
| R8 | How it rides | On the chain: every nested call and collect, the events the chain emits, and the statements a mod makes from it. Timers and stream items carry it in a later cut (§2.3) | C |
| R9 | The field a mod receives | `watane:host/caller.interaction() -> option<string>`: an opaque, versioned token. A pure read with no grant (§2.4) | H |
| R10 | Signature on the record | First cut: the field is there and the signature part is empty. Later: a per-home interaction key, which the identity key certifies when verification is designed. Never the identity key (§2.5) | C |
| R11 | Approved updates | The ordinary path: Alice merges, publishes and installs through the app. The factory shows the evidence and never asks for `Manage`. Pre-approved updates are refused (§3) | C |

## 1. Signed statements (outcome 1)

### 1.1 What a statement is and what it is not

Three kinds of record are easy to confuse:

| Record | Who makes it | What it shows | Leaves the home? |
|---|---|---|---|
| **Interaction record** (§2) | the host, at every top-level call | that this home received this call from this page or agent at this time | only inside a statement |
| **Local receipt** (today, §1.2 of TECHNICAL) | the factory mod, from what Alice enters | what Alice recorded | no |
| **Signed statement** (this section) | a mod writes the body; the participant's key signs it after she confirms | that this person said this about this subject | yes, carried by a mod or by the person's own tools, never by watane |

A statement is **evidence and never a credential**. No part of watane or the factory
treats a statement as permission to act:
- A merge needs Alice's own action on GitHub at the guarded head. The factory holds no
  merge credential (TECHNICAL §4).
- An install or a new grant needs the app's plan and consent confirmation (host §12.1,
  W35).
- Foreman's states advance on Alice's local actions (§1.2), never on a received statement.

This is why replay cannot authorize anything: there is no consumer that would take a
replayed statement as permission. The binding rules below keep a statement from even
*looking* like evidence for another subject.

### 1.2 The kinds

Common envelope. All factory statements share it, and attitudes can share it too.

```
signed bytes = "watane/statement/v1" 0x00 <mod identity> 0x00 <kind> 0x00 <body bytes>
body         = canonical JSON: UTF-8, keys sorted, no whitespace, integers only, at most 32 KiB
statement id = SHA-256 of the signed bytes, lowercase hex
```

Fields that every body has: `subject` (the immutable identity of the thing the
statement is about), `at` (unix ms), `interaction` (the token of §2 for the call that
asked for the statement, or null), and optionally `supersedes` (an earlier statement id
of the same signer, kind and subject). A later kind that changes fields is a new kind,
as with `dist`'s bodies.

| Kind | Body fields beyond the common ones | Signer and key | Where it lives | What a replay cannot do |
|---|---|---|---|---|
| `slice-intent` | `project` (canonical URL), `slice`, `plan_revision`, `base`, `branch` (§1.1 snapshot), `snapshot` (SHA-256 of the exact imported snapshot text), `scope` and `acceptance` (copied, bounded), `profiles` (the role profile names the run may use) | Alice, at dispatch in Planning; identity key through a sign request | factory store; exported file | It cannot start a run in another project, at another base or under other profiles: the subject is (project, slice, plan revision, base), and Foreman starts runs only from Alice's import (§1.1), not from a statement. It cannot widen a run: profiles still need the kernel's `access` entry and Alice's consents. |
| `review-verdict` | `project`, `pr`, `head` (full object ID), `base`, `verdict` (`approve` or `changes`), `findings` (location and reason, bounded), `voice` (`agent:<factory identity>/reviewer/<profile>`), `vendor`, `session` (kernel session id), `input` (SHA-256 of the exact review input), `excerpt` (SHA-256 of the transcript range, not the text) | Alice, as witness to the agent's verdict (R4); identity key | factory store; exported file | It cannot approve another head: the subject is (project, PR, head). It is never a merge decision (TECHNICAL §4: "a merge, a valid signature and a factory review each establish different facts"). It carries no transcript, only hashes. |
| `merge-decision` | `project`, `pr`, `approved_head`, `merge_commit` (separate fields, as in the receipt), `verdict` (the `review-verdict` statement id it relies on), `checks` (SHA-256 of the check evidence) | Alice; identity key | factory store; exported file | It cannot merge anything: merging is Alice's GitHub action, and the statement is signed after it, from the receipt. It cannot be moved to another PR or head: the subject is (project, PR, approved head, merge commit). |
| `release` | watane's existing kind (dist §4.1, pkg §7): slug, version, package hash, grants, origin | Alice; identity key, through `dist` with its own confirmation (W13, unchanged) | Alice's own channel, carried by `dist` as today | Unchanged: a release grants nothing; installs go through the plan and its confirmation. |
| `release-source` | `release` (`<publisher key>/<slug>@<version>`), `package` (SHA-256 of the package), `repository`, `source_commit` (the merged commit the package was built from), `merge` (the `merge-decision` statement id), `grants_added` (grants that the previous release did not request) | Alice; identity key, through a sign request | factory store; exported file | It cannot make a release installable or widen grants: installation reads only the channel's `release` and the plan. A mismatch between this statement and the package is something to show, never something to act on. |
| `withdraw` | `statement` (an earlier statement id of the same signer), `reason` | the same signer | the same place | It does not erase a copy someone already holds. Readers take the newest statement of a signer for a subject, as attitudes takes the newest attitude. |

**Release, options.** (R5-a, recommended) keep watane's `release` statement as it is, and
link it with `release-source`. No watane format changes. (R5-b) add the source revision
to the release body. pkg §7 makes a body change a new kind, a format change in `dist`,
`pkg` and every reader (Door H), and it would put a factory need into the substrate.
(R5-c) rely on the `repository` claim (W29) and a tag. A tag can move and proves nothing.

### 1.3 Who signs, with what key (R2)

| Option | What it is | For | Against |
|---|---|---|---|
| **K1** (recommended) | A sign request on the host. A mod hands over (kind, body). The app shows the mod, the kind and the body and asks the participant. On yes, the host signs the domain-separated bytes with the identity key and returns the signature and key. | One key, already known to everyone who follows Alice's channel. Signed by a person through an approved control, as §5 prefers. Matches attitudes' W1 ask ("sign a batch with the identity after the participant confirms it"). The confirmation floor holds: no mod and no agent signs. | Amends W13 ("only `dist` signs with the participant key"). The consent view must render a mod's body faithfully. A participant who confirms carelessly signs what the mod wrote. |
| K2 | A key per mod, kept by the app, that the identity key certifies once | Fewer prompts | A key that signs without a prompt is the delegated key that attitudes Q2 says weakens a security check. The certificate itself is a new statement the channel has to carry. |
| K3 | Outside watane: Alice's git or SSH signing key signs the exported files | No watane change | The factory cannot ask for it. The key is not the one people follow. The signature ties to GitHub's view of the key. |

The K1 sign request reuses the shape of the manage requests (host §6.10, §12.1):

```wit
interface sign {                                   // importing it is a new grant kind, `sign`
  record statement { kind: string, body: string }  // body: canonical JSON, at most 32 KiB
  /// Asks the participant. Returns the request id; the answer comes later, as for `manage.request`.
  request: func(batch: list<statement>) -> string;
  /// none while pending; ok: one signature (64 bytes) per statement, in order; err: refused or failed.
  answer: func(id: string) -> option<result<list<list<u8>>, string>>;
  /// The identity key in log §4.1's text form, or none in a home without identity (a preview).
  key: func() -> option<string>;
}
```

- **Domain separation.** The host signs only bytes that start with
  `watane/statement/v1\0<the calling mod's identity>\0`, and it builds that prefix itself.
  So a mod cannot get a signature that reads as a `log` entry, a `dist` body or another
  mod's statement. A watane slice checks that no `log` §4.4 signed bytes can start with
  this prefix.
- **A batch** is one confirmation. Alice confirms the verdict and the merge decision she
  is about to record together, and attitudes confirms a share.
- **A preview** has no identity (W5). There `answer` gives `err("no identity")`, and dev's
  fakes return a fixed test key.
- **Never an agent.** A sign request whose origin client is an agent handle, or whose
  chain runs on borrowed authority (host §19.5), is refused before the app sees it. W39
  stays whole: no agent signs.

### 1.4 Where statements live (R3)

V7 rules out watane as the carrier. The options:

| Option | What it is | Assessment |
|---|---|---|
| **L1** (recommended) | The factory stores each signed statement and exports it as a file `<statement id>.json` (envelope, body, key, signature). Alice pushes the files with her own git to an append-only `watane-statements` branch of the project. The guarded `main` stays untouched, and the merge decision is signed after the merge. | The person's own tool carries them. Anyone with the repository and Alice's channel key can check them later. GitHub stays a host of bytes, not of trust. |
| L2 | In Alice's watane channel, as a new kind | Against V7: watane would carry them. |
| L3 | In the factory's store only | Nothing travels, so it is not V7. |
| L4 | `git notes` on the commits | Notes are easy to lose on fetch and are not shown by most hosts. |

### 1.5 Supersession, withdrawal and visibility

- **Supersession**: a new statement of the same kind and subject with `supersedes`.
  Readers take the newest one by the same signer.
- **Withdrawal**: the `withdraw` kind. It removes nothing that others already copied.
- **Visibility**: whatever the project's repository allows. A private repository keeps
  the statements private. Statements carry hashes of transcripts and inputs, never the
  text.

## 2. The interaction signature (outcome 2)

### 2.1 The problem and where to mint (R6)

Today a page call runs as `Caller::Page` (host §8.2). At the first nested call the
host sets the caller to `mod:<C>` (host §6.6, nested call step 2). The page is lost there.
`caller.identity` then names only the immediate caller. The origin client travels with
the chain (host §19 Terms), but no mod can read it, and it names a mod, not an interaction.
Attitudes marks its `self` rule interim for exactly this reason (attitudes#33).

| Option | Where | For | Against |
|---|---|---|---|
| **I1** (recommended) | The host, when it creates the chain of a top-level call: `run_start` in `host/src/runtime/call.rs` builds it for page `/call` and `/channel`, MCP `tools/call` and the app's calls | The host is the one place every interaction passes. Within a home, a mod reads the record from the host, not from its caller's arguments, so a mod in the middle cannot forge it. **Inside a home, the host is the guarantee, and no mod has to verify anything.** | It shows that a page of mod M made the call. It does not show that a person's gesture did (§2.6). |
| I2 | The app, on a user gesture in its webview, passing a mark to the host | It comes closer to "a person did this" | Pages talk to the host over loopback HTTP, not through the app. The app would need an injected bridge, and a page in another browser has none. It can be added later as a `gesture` field on top of I1. |
| I3 | The page (`watane.js`) | none | The page's own code could forge it. Refused. |

### 2.2 What it binds (R7)

One record per top-level chain, as canonical JSON (keys sorted):

| Field | Value |
|---|---|
| `v` | `1` |
| `id` | 128 random bits, base64url |
| `home` | the home's identity key (log §4.1 text form): the person, as people outside know them. `null` in a home with no identity, such as a preview |
| `source` | `page`, `agent:<handle-name>` or `app` |
| `client` | the origin client's identity (`<publisher>/<slug>` or `local/<slug>`): for a page, the mod of the page |
| `connection` | the page's `/channel` connection id, or `null` |
| `fn` | the top-level `<interface>.<function>` |
| `args` | SHA-256 of the arguments as the host received them (canonical JSON, host §6.9) |
| `at` | unix ms |

It binds the person (`home`), the mod page (`client` with `source` `page`, and
`connection`) and the call (`fn`, `args`, `at`, `id`). It holds no argument text, so a
mod that stores it learns nothing the call itself did not show.

### 2.3 How it rides (R8)

- **Nested calls and collects**: they run inside the same `Chain` struct, which already
  carries `connection` the same way. A nested call is invoked with the same chain, so
  `caller.interaction()` returns the same record at any depth. That is the page origin
  that host §6.6 loses at the first hop, carried as provenance.
- **Events**: the delivery chain (`process` in `call.rs`) takes the record from the
  emitting chain, through the event record. A subscriber is still its own origin client
  (S61). The record is provenance only, so carrying it gives the subscriber no authority.
- **Statements**: a mod puts the token in a statement's `interaction` field (§1.2) and in
  the provenance of what it stores (attitudes `prov`). That is how the signature
  "propagates through everything" outside the call graph too.
- **Timers and stream items**: a firing or an item call is not an interaction, and
  `caller.interaction()` returns none there in the first cut. A later cut can store the
  token of the call that set the timer or opened the stream, as the origin client is
  stored today (host §7, timer rows). That changes a format on disk, so it waits for a
  need.
- **Agent calls**: `source` is `agent:<handle>`, and `client` is the handle's origin
  client (host §19 Terms). This is an agent's interaction, not a person's. A mod that
  reads it can tell the two apart.

**It confers no authority**, exactly like the firing-origin read (host §19.6). The host
does not check it, and neither grants nor consents depend on it.

### 2.4 The field a mod receives (R9) and the smallest host change

```wit
interface caller {
  who: func() -> string;
  identity: func() -> string;
  connection: func() -> option<string>;
  /// The interaction that started this chain (host 19, interaction record): an opaque token
  /// "wi1.<base64url payload>.<base64url signature or empty>", at most 1 KiB. None for a timer
  /// firing, a stream item, or a call of the host's own. A pure read, no grant, no authority.
  interaction: func() -> option<string>;
}
```

The smallest host change, in the watane repository and not this one:
1. `Chain` gets `interaction: Option<Arc<str>>` beside `connection`.
2. `run_start` mints it for page, agent and app calls, and the event `process` copies it
   from the emitting chain.
3. `caller.interaction` is wired in `linker.rs` like `connection`.
4. dev's contract tests let a step set the token, defaulting to a fixed fake for a page
   step, so mods can test what they store.

It needs no new grant, no change on disk and no change to the app in the first cut. The
token is opaque. The payload is plain base64url JSON, so a mod *can* show its fields
without verifying anything. A mod treats the token as input data: it bounds it (at most
1 KiB, prefix `wi1.`) before storing it, as TECHNICAL §4 requires of every input.

### 2.5 The signature on the record (R10)

| Option | For | Against |
|---|---|---|
| **H-a** (recommended now) | The token has its signature part, left empty: room, as the human asked | Nothing outside the home can check it yet, but nothing outside could check a signature by an uncertified key either |
| H-b (next, with verification) | A per-home interaction key, kept by the app behind the in-process account source (host §12.1), signs `watane/interaction/v1\0<payload>`, and the identity key certifies that key once | A per-call Ed25519 signature is cheap. Domain separation keeps it from ever reading as a statement (probe below) |
| H-c | The identity key signs every record | Any page script, and any local program that calls loopback as a page (host §6 "Not protected"), would get identity-key signatures over chosen bytes: a signing oracle. Against W13. Refused |

**Probe** (throwaway, Node `crypto`, not committed): a v1 payload with a real-length
publisher key, a 22-character id and connection, a SHA-256 argument hash, and an Ed25519
signature over the tagged bytes made a **541-byte** token. The signature verified over
the tagged bytes and failed over the untagged payload. That confirms the 1 KiB bound and
the domain separation of H-b.

### 2.6 Limits, stated plainly

- The record shows that a call came from a page of mod M in this home. It does not show
  that a person clicked: page code can call without a gesture, and another program of the
  same user can call loopback as a page (host §6, not protected). I2 can add a `gesture`
  field later.
- A mod in the middle can make any nested call under the chain's record. The record says
  how the chain *began*, not that the person asked for this nested call. A receiver that
  needs more pairs the record with its immediate caller (`caller.identity`), which
  attitudes already stores. The approval stays per identity: attitudes decides which
  identities may state `self` under a page interaction, and that is attitudes' rule to
  write (its Q6 and F-AGT-6).
- Outside the home, nothing proves anything until H-b and a verifier exist. That is by
  the human's instruction: make room, do not design verification.

### 2.7 What the factory and attitudes do with it

- **Factory**: it stores the token with each local receipt and evidence record (TECHNICAL
  §1.2), and copies it into each statement's `interaction` field. It never checks it.
  This adds to the input boundary of `logic/src/evidence.rs` (bound, then store).
- **Attitudes** (its Q6, attitudes#33): it stores the token in `prov` when the host
  supplies it. Whether a `self` attitude from another mod is allowed under a page record
  of that mod is attitudes' rule. This design only supplies the field.

## 3. Approved updates (outcome 3)

The decision JF2 needs (TECHNICAL §5, row "Update and authority"; §6, After JF1 item 3):
how does Alice approve a candidate factory release, and what may the factory do toward
installing it?

| Option | What it is | For | Against |
|---|---|---|---|
| **U1** (recommended) | The ordinary path. Alice merges, publishes with `watane-dev publish --push` (W30) and installs or updates in the app, which shows the plan and asks for new grants. The factory shows the chain of evidence (`slice-intent` to `review-verdict` to `merge-decision` to `release-source` to the channel's `release`) and flags a mismatch, such as a package hash that differs or `grants_added` that are not empty. It holds no `Manage` grant. | It uses only existing controls. Each action has its own authority (VISION goal 2). The running release keeps serving while Alice decides. Declining keeps the old version. | Alice switches between three places: GitHub, the terminal and the app. |
| U2 | Foreman asks `watane:host/manage` for `update(factory)` | One click from Foreman, and the app still decides | `Manage` is a broad grant: it reads every mod and can disable any. TECHNICAL §5 asks for a separate authority review. |
| U3 | Pre-approval: Alice signs "install releases matching X", and the host or the factory applies a matching update without asking | No prompts | A statement would authorize by replay, which §5 rules out. It changes the confirmation floor (F-AGENT-4). Refused. |

What Alice's approval binds under U1: the release ref and package hash that the app's plan
shows. The factory's `release-source` statement links them to the reviewed head and the
merge. If the package differs from the merged source, the factory shows that and changes
nothing. Compatibility of the run records across an update follows the ordinary state
rules: an incompatible candidate is declined and the old release kept (FUNCTIONAL JF2
outcome 3).

## 4. Asks of other projects

These proposals are for the deputy to carry. This slice changes neither project.

| To | Ask | Recommendation |
|---|---|---|
| watane (spec, host, dev) | `caller.interaction` and the interaction record (§2.4), first cut H-a | R6–R10 |
| watane (spec W13, host, app) | The sign request (§1.3, K1) and its consent view | R2; a watane design slice of its own, with the adversary step, since it is a signing boundary |
| attitudes | Store the token in `prov` and settle `self` under Q6 | Its Q6 already says so; this design names the field |

## 5. Doors and costs to undo (outcome 4)

**Door H**: costly or impossible to undo once used. **Door C**: cheap to change later.

| Choice | Door | Cost to undo |
|---|---|---|
| R1 Statement envelope (domain tag, canonical JSON, statement id = SHA-256) | **H** | Signed statements stay in other people's hands forever. A change is a new `v2` tag, and readers must keep reading `v1` |
| R2 Identity key signs mod statements (amends W13) | **H** | Signatures cannot be recalled. Undoing means stopping new signatures and living with every statement already signed. A careless confirmation is permanent. Withdraw statements only mark them |
| R2 New grant kind `sign` | **H** | A grant kind is in pkg's release encoding (pkg §7.2). Removing it breaks every release that requests it |
| R9 `caller.interaction` in `watane:host` WIT | **H** | Mods that import it fail to link on a host without it. Removing it needs a version bump of `watane:host` |
| R7 Token format `wi1` and its fields | **H** for stored copies | Attitudes and the factory store tokens permanently. A new `wi2` must coexist, and readers keep `wi1` |
| R10 First cut without a signature | C | Adding H-b fills the empty part. Old tokens stay unsigned, and readers already treat a signature as optional |
| R10 Never the identity key for interactions | C to keep. Choosing H-c would be H | Choosing H-c would hand out signatures that cannot be recalled |
| R3 Statements on a `watane-statements` branch | C | Copy the files elsewhere. Their ids and signatures do not depend on where they are |
| R4 Alice witnesses the agent's verdict | C | A later reviewer key adds a second signature. Old verdicts keep Alice's |
| R5 `release-source` statement, not a new release kind | C | A later release kind with the revision makes it redundant. Old ones stay readable |
| R6 Host mints, R8 events carry it | C | Internal to the host. Narrowing what carries a record later only removes provenance |
| R8 Timers and streams later | C | Adding it changes the timer row on disk then (host §7) |
| R11 Approved updates on the ordinary path | C | U2 can be added after its own authority review. Nothing is built that U1 would have to unbuild |
| Sequencing (TECHNICAL §5, already decided) | C | Migrate JF1's local receipts into `merge-decision` statements, signed when Alice confirms them |

## 6. Order of work after the veto

1. watane: the interaction record (R6–R10, H-a). This is small and unblocks attitudes Q6.
2. Factory: store the token with receipts and evidence (R8 for the factory, the §4
   boundary in `evidence.rs`).
3. watane: the sign request (K1) as its own design slice, with the adversary step.
4. Factory: the statement kinds and the export (R1, R3–R5), then JF2 on U1 (R11).
5. Later: H-b (the interaction key and its certificate) and verification, when the human
   asks for the verification side.
