#!/bin/sh
# Tests scripts/fetch-tool.sh with a stand-in "curl" that serves a local
# archive. With the right checksum, the program is unpacked and can be run. The
# script must write nothing if the checksum is wrong or the archive lacks the
# program. With --dry-run, the script checks everything and writes nothing. Run
# the test from the repository root:
#
#     sh scripts/tests/test-fetch-tool.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

script="$(pwd)/scripts/fetch-tool.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

mkdir -p "$work/pkg/tool-1.0" "$work/bin" "$work/out"
printf '#!/bin/sh\necho hello\n' >"$work/pkg/tool-1.0/tool"
tar -czf "$work/tool.tar.gz" -C "$work/pkg" tool-1.0
sum=$(sha256sum "$work/tool.tar.gz" | cut -d ' ' -f 1)
wrong=$(printf '%064d' 0)

# A "curl" that writes the local archive wherever -o points.
cat >"$work/bin/curl" <<SH
#!/bin/sh
while [ \$# -gt 0 ]; do
    if [ "\$1" = "-o" ]; then cp "$work/tool.tar.gz" "\$2"; exit 0; fi
    shift
done
exit 1
SH
chmod +x "$work/bin/curl"
url=https://example.invalid/tool.tar.gz

fetch() {
    PATH="$work/bin:$PATH" sh "$script" "$@" 2>&1
}

fail() {
    echo "FAIL: $*"
    failures=$((failures + 1))
}

said=$(fetch --dry-run "$work/out" "$url" "$sum" tool-1.0/tool) || fail "--dry-run failed: $said"
[ -e "$work/out/tool" ] && fail "--dry-run wrote the program"
case $said in *"$work/out/tool"*) ;; *) fail "--dry-run left out the path of the program: $said" ;; esac

said=$(fetch "$work/out" "$url" "$wrong" tool-1.0/tool) && fail "a wrong checksum was accepted: $said"
[ -e "$work/out/tool" ] && fail "a wrong checksum still wrote the program"

said=$(fetch "$work/out" "$url" "$sum" tool-1.0/missing) && fail "a missing program was accepted: $said"
[ -e "$work/out/missing" ] && fail "a missing program still left a file"

said=$(fetch "$work/out" "$url" "$sum" tool-1.0/tool) || fail "the right checksum failed: $said"
[ -x "$work/out/tool" ] || fail "the program is not there, or not executable"
[ "$("$work/out/tool" 2>&1)" = hello ] || fail "fetch-tool.sh installed something other than the program in the archive"

[ "$failures" -eq 0 ] || exit 1
echo "test-fetch-tool: ok"
