# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

S171 (below).

## Sketched

### S171: a cloud team runs the real watane host (upkeep, guard)

Sketched 2026-11-28 by Deputy Paper. Builder claude, against rule 3's count (Codex's turn): the outcome is a run in the Claude cloud, which only a Claude team can check; reviewer codex. In flight (cloud, builder claude, routine `trig_014ffszc14jdhJs1c562iWj9`, 19:36 UTC). Delivered PR #11, CI green, its user-sim ACCEPTED JF1-1 on the real host (#7); r1 Codex review https://chatgpt.com/local/6b0b49b4-75b4-83ed-b54e-2c06c3b6804c 21:40 UTC. Smaller than the size rule: it unblocks the user-sim of every slice of this repository (evidence #7).

Issues: #7, #6. Outcomes: `.claude/factory/cloud-setup.sh` installs `watane-dev` and the `watane` host from a watane commit at or after S101 (00cd4872, the IPv4-only fallback; v0.1.0 predates it) and the crate allowlist; in the Claude cloud, a user-sim of JF1-1's four outcomes runs on the real host and its result is posted on #7 (which closes on success, or gets the next step); #6's two lines land in TECHNICAL 1.1; CI green.

Touches: `.claude/factory/`, `spec/` (1.1 only), `factory/`. Constraints: no change to watane itself (a watane fix it needs becomes a watane issue, and the outcome names it); the Codex environment's setup is an account setting, not this slice's (say what it would need in #7). Protects: *guard*.

## Done

## Deputy decisions

- 2026-11-28 (Deputy Scissors): JF1-1 merged with user-sim `not run (environment)`: neither cloud can run watane's real host (#7); the builder's Chromium checks of all four outcomes on `watane-dev serve`, the reviewer's validators and adversary HELD, and CI's macOS gate stand in. Clause: deputy skill 6.1 (outcomes checked on the real programs). Undo: a user-sim run of JF1-1 once a cloud can run the host (#7).

## Human answers

- 2026-11-28 (to Deputy Paper, JF1-ADOPT): adopt this repository into the collection; the mod's slug is `factory`, signed with the human's own maker identity (as for the other watane-mods). On the human's request Deputy Paper added this repository to the Codex `watane` environment (2026-11-28).

## Waiting on the human

## Friction

- (JF1-1) watane v0.1.0 needs an IPv6 loopback, which the Claude cloud lacks; `cloud-setup.sh` installs neither the `watane` host nor the crate allowlist; the `spec-adopt` skill was missing in the cloud; the foreman built all four tasks itself (0 implementer runs). Evidence: #7.

## Suite time
