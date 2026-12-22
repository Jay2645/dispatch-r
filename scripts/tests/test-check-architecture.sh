#!/bin/sh
# Tests scripts/check-architecture.py. A stand-in "cargo" prints the metadata of
# the workspace. The script must accept a Dispatch-R crate that depends on a
# stand-alone one, and refuse a stand-alone crate that depends on a Dispatch-R
# one. If cargo fails or cannot be found, the script prints the error and stops
# with status 2. Run it from the repository root:
#
#     sh scripts/tests/test-check-architecture.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

script="$(pwd)/scripts/check-architecture.py"
python=$(command -v python3)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0
mkdir "$work/bin" "$work/empty"

# A "cargo" that prints the metadata in $work/metadata.json, or fails as told.
cat >"$work/bin/cargo" <<SH
#!/bin/sh
if [ -e "$work/broken" ]; then echo "error: could not find Cargo.toml" >&2; exit 101; fi
cat "$work/metadata.json"
SH
chmod +x "$work/bin/cargo"

fail() {
    echo "FAIL: $*"
    failures=$((failures + 1))
}

check() {
    PATH="$1" "$python" "$script" 2>&1
}

cat >"$work/metadata.json" <<'JSON'
{"packages": [
  {"name": "dispatchrr-core", "dependencies": [{"name": "loconet"}, {"name": "serde"}]},
  {"name": "loconet", "dependencies": [{"name": "serde"}]}
]}
JSON
said=$(check "$work/bin:/usr/bin:/bin") || fail "a good workspace failed: $said"

cat >"$work/metadata.json" <<'JSON'
{"packages": [
  {"name": "dispatchrr-core", "dependencies": [{"name": "loconet"}]},
  {"name": "loconet", "dependencies": [{"name": "dispatchrr-core"}]}
]}
JSON
said=$(check "$work/bin:/usr/bin:/bin")
status=$?
[ "$status" -eq 1 ] || fail "a bad dependency gave exit status $status: $said"
[ "$said" = "loconet (a stand-alone crate) depends on dispatchrr-core (a dispatchrr- crate)" ] ||
    fail "a bad dependency was reported as: $said"

touch "$work/broken"
said=$(check "$work/bin:/usr/bin:/bin")
status=$?
[ "$status" -eq 2 ] || fail "a failing cargo gave exit status $status: $said"
case $said in *"could not find Cargo.toml"*) ;; *) fail "cargo's error was not shown: $said" ;; esac
case $said in *Traceback*) fail "a failing cargo gave a traceback: $said" ;; esac

said=$(check "$work/empty")
status=$?
[ "$status" -eq 2 ] || fail "a missing cargo gave exit status $status: $said"
case $said in *cargo*) ;; *) fail "a missing cargo was not named: $said" ;; esac
case $said in *Traceback*) fail "a missing cargo gave a traceback: $said" ;; esac

[ "$failures" -eq 0 ] || exit 1
echo "test-check-architecture: ok"
