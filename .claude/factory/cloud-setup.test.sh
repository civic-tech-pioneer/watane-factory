#!/bin/sh
# .claude/factory/cloud-setup.test.sh: checks cloud-setup.sh with fake cargo, rustup and watane-dev on
# PATH (S171-1): it installs both watane programs at the pinned commit unless cargo's record already
# has them there, runs doctor's env.allowlist fix, and does nothing off the cloud or without a mod.
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
REV=00cd4872fa5a43cd5a80d09500c24e955f23d20b
fails=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fails=$((fails + 1)); }

# A sandbox: a project with or without wit/world.wit, a CARGO_HOME, and fakes that log their calls.
setup() {
  t=$(mktemp -d)
  mkdir -p "$t/proj/wit" "$t/bin" "$t/cargo/bin"
  : > "$t/proj/wit/world.wit"
  log=$t/log
  cat > "$t/bin/cargo" <<EOF
#!/bin/sh
echo "cargo \$*" >> "$log"
EOF
  cat > "$t/bin/rustup" <<EOF
#!/bin/sh
echo "rustup \$*" >> "$log"
EOF
  # doctor reports the allowlist as missing; its fix is a command line the script runs as given.
  cat > "$t/bin/watane-dev" <<EOF
#!/bin/sh
echo "watane-dev \$*" >> "$log"
printf '%s' '{"schema":1,"command":"doctor","ok":false,"errors":[{"code":"env.watane_missing","message":"m","fix":"Install watane"},{"code":"env.allowlist","message":"the crate allowlist at /v is missing","file":"/v","line":null,"column":null,"fix":"'"'"'$t/bin/vendor.sh'"'"' '"'"'/v'"'"'"}],"warnings":[]}'
EOF
  cat > "$t/bin/vendor.sh" <<EOF
#!/bin/sh
echo "vendor \$*" >> "$log"
EOF
  chmod +x "$t/bin/"*
  : > "$log"
}
run() {  # run [<CLAUDE_CODE_REMOTE>]
  env PATH="$t/bin:/usr/bin:/bin" CARGO_HOME="$t/cargo" CLAUDE_PROJECT_DIR="$t/proj" \
    CLAUDE_CODE_REMOTE="${1-true}" sh "$here/cloud-setup.sh"
}
has() { grep -qF -- "$1" "$log"; }

# AC1: a fresh container installs both programs at the pinned commit, with --locked.
setup; run; status=$?
if has "cargo install" && has "--locked" && has "--git https://github.com/civic-tech-pioneer/watane" \
   && has "--rev $REV" && has "watane-dev watane-host"; then ok "ac1_installs_at_pinned_rev"; else bad "ac1_installs_at_pinned_rev"; cat "$log"; fi
[ "$status" -eq 0 ] && ok "ac3_exits_0" || bad "ac3_exits_0"
# AC2: the fix of doctor's env.allowlist error runs, as given.
if has "vendor /v"; then ok "ac2_runs_allowlist_fix"; else bad "ac2_runs_allowlist_fix"; cat "$log"; fi
rm -rf "$t"

# AC1: both recorded at the pinned commit: no install, the fix still runs.
setup
cat > "$t/cargo/.crates.toml" <<EOF
[v1]
"watane-dev 0.1.0 (git+https://github.com/civic-tech-pioneer/watane?rev=$REV#$REV)" = ["watane-dev"]
"watane-host 0.1.0 (git+https://github.com/civic-tech-pioneer/watane?rev=$REV#$REV)" = ["watane"]
EOF
run
if ! has "cargo install" && has "vendor /v"; then ok "ac1_no_install_when_recorded"; else bad "ac1_no_install_when_recorded"; cat "$log"; fi
rm -rf "$t"

# AC1: an older watane-dev (v0.1.0's commit) and no host: install again.
setup
cat > "$t/cargo/.crates.toml" <<EOF
[v1]
"watane-dev 0.1.0 (git+https://github.com/civic-tech-pioneer/watane?tag=v0.1.0#0db1e43d56ddcc3cb882fe73dfe28e121a02d7be)" = ["watane-dev"]
EOF
run
if has "--rev $REV"; then ok "ac1_reinstalls_old_rev"; else bad "ac1_reinstalls_old_rev"; cat "$log"; fi
rm -rf "$t"

# AC3: off the cloud, or without a mod: nothing runs.
setup; run ""; status=$?
if [ ! -s "$log" ] && [ "$status" -eq 0 ]; then ok "ac3_off_cloud_does_nothing"; else bad "ac3_off_cloud_does_nothing"; fi
rm -f "$t/proj/wit/world.wit"; run; status=$?
if [ ! -s "$log" ] && [ "$status" -eq 0 ]; then ok "ac3_no_mod_does_nothing"; else bad "ac3_no_mod_does_nothing"; fi
rm -rf "$t"

[ "$fails" -eq 0 ] && echo "cloud-setup.test.sh: all passed" || { echo "cloud-setup.test.sh: $fails failed"; exit 1; }
