#!/bin/sh
# .claude/factory/cloud-setup.sh: SessionStart hook (.claude/settings.json). Readies an Anthropic cloud
# container for a mod's gate and its user-sim: the Wasm target, watane-dev and the `watane` host, built
# from a pinned watane commit (the release ships only a macOS build), and the crate allowlist that
# doctor asks for. Does nothing on the Mac, or in a project with no mod code yet.
# The commit is after watane S101: `serve` falls back to 127.0.0.1 alone where the container has no
# IPv6 loopback, as the Claude cloud has none (v0.1.0 predates it). Test: cloud-setup.test.sh.
# A fresh build of both takes about 13 minutes on 4 cores: the hook's timeout is 1800 s.
[ "${CLAUDE_CODE_REMOTE:-}" = true ] || exit 0
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
[ -f wit/world.wit ] || exit 0
REPO=https://github.com/civic-tech-pioneer/watane
REV=00cd4872fa5a43cd5a80d09500c24e955f23d20b
BIN=${CARGO_HOME:-$HOME/.cargo}/bin
export PATH="$BIN:$PATH"
rustup target add wasm32-wasip2 >/dev/null 2>&1
# cargo's install record names each package's source commit after `#`.
record=${CARGO_HOME:-$HOME/.cargo}/.crates.toml
at_rev() { grep -q "^\"$1 [^\"]*#$REV)\"" "$record" 2>/dev/null; }
if ! at_rev watane-dev || ! at_rev watane-host; then
  cargo install -q --locked --force --git "$REPO" --rev "$REV" watane-dev watane-host >/dev/null 2>&1
fi
# The allowlist: run doctor's env.allowlist fix as given (watane-dev's own vendor.sh into its folder).
home=$(mktemp -d)
fix=$(WATANE_HOME=$home watane-dev doctor --json 2>/dev/null |
  sed -n 's/.*"code":"env\.allowlist"[^}]*"fix":"\([^"]*\)".*/\1/p')
rm -rf "$home"
[ -n "$fix" ] && sh -c "$fix" >/dev/null 2>&1
exit 0
