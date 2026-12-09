#!/usr/bin/env bash
# Zweck: cargo-test-one.sh baut nur das Ziel, in dem der Test steht (--lib, --bins,
#        --test <datei>), und fällt auf alle Ziele zurück, wenn das nichts trifft.
# Aufruf: ./scripts/test-cargo-test-one.sh
# Kontext: Wegwerf-Crates unter mktemp; ein Stub-Cargo (XBABEL_CARGO_BIN) protokolliert
#          die Argumente, es wird nichts kompiliert.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ONE="$ROOT/scripts/cargo-test-one.sh"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

export XBABEL_CARGO_LOCK_FILE="$tmp/cargo.lock"
export XBABEL_TEST_ONE_ROOT="$tmp/repo"

fail() {
  echo "[test-cargo-test-one] FAIL: $*" >&2
  exit 1
}

# --- Wegwerf-Crates ----------------------------------------------------------
crate() {
  local dir="$tmp/repo/crates/$1" name="$1"
  mkdir -p "$dir/src"
  printf '[package]\nname = "%s"\n' "$name" >"$dir/Cargo.toml"
}
put() {
  mkdir -p "$(dirname "$tmp/repo/$1")"
  printf '%s\n' "$2" >>"$tmp/repo/$1"
}

# Nur Binary (wie xbabel-app): Tests in Modulen unter src/.
crate appbin
put crates/appbin/src/main.rs 'mod ctl;'
put crates/appbin/src/ctl/mod.rs 'fn t_bin() {}'
# Library + Binary + Integrationstests.
crate both
put crates/both/src/lib.rs 'mod x;'
put crates/both/src/x.rs 'fn t_lib() {}'
put crates/both/src/x.rs 'async fn t_dup() {}'
put crates/both/src/main.rs 'fn t_main() {}'
put crates/both/tests/flow.rs 'fn t_itest() {}'
put crates/both/tests/flow.rs 'fn t_dup() {}'
put crates/both/tests/suite/main.rs 'fn t_dir() {}'
put crates/both/tests/common/mod.rs 'fn t_helper() {}'
# Eine Crate unter vendor/teams-engine/crates/ mit anderem Paketnamen als der Ordner.
mkdir -p "$tmp/repo/vendor/teams-engine/crates/calling/src"
printf '[package]\nname = "teams-calling"\n' >"$tmp/repo/vendor/teams-engine/crates/calling/Cargo.toml"
put vendor/teams-engine/crates/calling/src/lib.rs 'fn t_vendor() {}'

args() {
  "$ONE" --target-args "$1" "$2"
}

expect_args() {
  local crate="$1" test="$2" want="$3" got
  got="$(args "$crate" "$test")" || fail "--target-args $crate $test failed"
  [[ "$got" == "$want" ]] || fail "$crate $test: got «$got», want «$want»"
}

# --- 1) Zielwahl --------------------------------------------------------------
expect_args appbin ctl::tests::t_bin "--bins"
expect_args both x::tests::t_lib "--lib"
expect_args both tests::t_main "--bins"
expect_args both t_itest "--test flow"
expect_args both suite::t_dir "--test suite"
expect_args teams-calling tests::t_vendor "--lib"
# Unklar: Hilfsmodul unter tests/, zwei Fundstellen, nicht gefunden → alle Ziele.
expect_args both t_helper ""
expect_args both t_dup ""
expect_args both t_nowhere ""
expect_args nosuchcrate t_bin ""

# --- 2) Ein Lauf übergibt das Ziel an cargo -----------------------------------
stub="$tmp/cargo"
cat >"$stub" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >>"$STUB_CALLS"
if [[ "${STUB_FAIL:-0}" == 1 ]]; then echo "error: boom"; exit 101; fi
if [[ "${STUB_TARGET_MISS:-0}" == 1 && " $* " =~ \ --(bins|lib|test)\  ]]; then
  echo "test result: ok. 0 passed; 0 failed"
else
  echo "test result: ok. 1 passed; 0 failed"
fi
EOF
chmod +x "$stub"
export XBABEL_CARGO_BIN="$stub"
export STUB_CALLS="$tmp/calls"

: >"$STUB_CALLS"
"$ONE" appbin ctl::tests::t_bin >/dev/null || fail "targeted run was not green"
[[ "$(wc -l <"$STUB_CALLS")" -eq 1 ]] || fail "targeted run called cargo $(wc -l <"$STUB_CALLS") times"
grep -q -- '-p appbin --bins' "$STUB_CALLS" || fail "cargo did not get --bins: $(cat "$STUB_CALLS")"
# --exact muss beim Test-Runner als Option ankommen: nach einem zweiten `--` wäre es
# nur ein weiterer Suchbegriff, und «tests::x» träfe auch «modul::tests::x».
grep -qxF -- 'test --locked -p appbin --bins -- ctl::tests::t_bin --exact' "$STUB_CALLS" \
  || fail "cargo args are not «… -- <test> --exact»: $(cat "$STUB_CALLS")"

# --- 3) Trifft das Ziel nichts: einmal ohne Ziel wiederholen ------------------
: >"$STUB_CALLS"
STUB_TARGET_MISS=1 "$ONE" appbin ctl::tests::t_bin >/dev/null 2>&1 \
  || fail "fallback to all targets was not green"
[[ "$(wc -l <"$STUB_CALLS")" -eq 2 ]] || fail "fallback: cargo called $(wc -l <"$STUB_CALLS") times, want 2"
if grep -qE -- '--(bins|lib|test)' <<<"$(tail -1 "$STUB_CALLS")"; then
  fail "fallback run still had a target"
fi

# --- 4) Kompilierfehler: kein zweiter Lauf, Exit-Code bleibt ------------------
: >"$STUB_CALLS"
set +e
STUB_FAIL=1 "$ONE" appbin ctl::tests::t_bin >/dev/null 2>&1
code=$?
set -e
[[ "$code" -eq 101 ]] || fail "compile error exit code was $code, want 101"
[[ "$(wc -l <"$STUB_CALLS")" -eq 1 ]] || fail "compile error triggered a second cargo run"

echo "[test-cargo-test-one] OK"
