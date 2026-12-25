#!/bin/sh
# Tests scripts/clean-backups.sh on a throwaway repository that has a remote.
# The backups folder beside the repository holds one old backup and one recent
# backup. The test cannot set a file's change time back, so it runs the script
# with a stand-in for `date` that moves the clock forward. The script must keep
# the old backup in each of these cases:
#
#   - Someone overwrote a backed-up file and did not commit the change.
#   - Someone made a commit on a side branch before the backup was made. The
#     commit has not been pushed.
#   - Someone tried to push that same commit, and the remote rejected the push.
#   - Someone made a commit on a detached HEAD before the backup was made. The
#     commit has not been pushed.
#
# If an old file lies loose in the backups folder, the script must report the
# file and must never delete it.
#
# The script must delete the old backup when both of these are true:
#
#   - No tracked file has an uncommitted change.
#   - Every commit made before the old backup has been pushed.
#
# The script must keep the recent backup. The test also makes a commit that is
# newer than the old backup and does not push that commit. The newer commit must
# not stop the script from deleting the old backup.
#
# If the script runs with no option, it only lists the backups and deletes
# nothing. The post-commit hook runs the script with --hook. With --hook, the
# script deletes old backups, prints one line, and always exits with status 0.
# The script needs GNU find. If GNU find is missing, the script prints an error.
#
# Run this test from the repository root:
#
#     sh scripts/tests/test-clean-backups.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

script="$(pwd)/scripts/clean-backups.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

git init -q --bare "$work/remote.git"
git init -q -b main "$work/project"
cd "$work/project" || exit 2
git config user.name test
git config user.email test@example.invalid
echo one >file.txt
git add file.txt
git commit -q -m one
git remote add origin "$work/remote.git"
git push -q origin main

backups="$work/project-backups"
mkdir -p "$backups/old"
cp file.txt "$backups/old/file.txt"
echo loose >"$backups/loose.txt"
sleep 2
cutoff=$(date +%s)
sleep 1
mkdir -p "$backups/recent"
cp file.txt "$backups/recent/file.txt"
sleep 1

# The time in `cutoff` is between the two backups. This stand-in for `date`
# reports the time 14 days after `cutoff`. By then, the backup named "old" is
# more than 14 days old, and the one named "recent" is not.
mkdir "$work/bin"
real_date=$(command -v date)
cat >"$work/bin/date" <<SH
#!/bin/sh
if [ "\$*" = "+%s" ]; then echo $((cutoff + 14 * 86400)); exit 0; fi
exec "$real_date" "\$@"
SH
chmod +x "$work/bin/date"

run() {
    PATH="$work/bin:$PATH" sh "$script" "$@" 2>&1
}

fail() {
    echo "FAIL: $*"
    failures=$((failures + 1))
}

# The hook must exit 0, say one line, and leave the old backup.
hook_keeps() {
    case_name=$1
    said=$(run --hook) || fail "$case_name: the hook did not exit 0: $said"
    [ "$(printf '%s\n' "$said" | wc -l)" -eq 1 ] || fail "$case_name: the hook said more than one line: $said"
    [ -d "$backups/old" ] || fail "$case_name: the old backup was removed"
}

said=$(run)
case $said in *"$backups/loose.txt: not in a folder; never removed"*) ;; *) fail "a dry run does not report the loose file: $said" ;; esac
case $said in *"$backups/old"*) ;; *) fail "a dry run does not name the old backup: $said" ;; esac
case $said in *"$backups/recent"*) fail "a dry run names the recent backup: $said" ;; esac
[ -d "$backups/old" ] || fail "a dry run removed the old backup"

echo overwritten >file.txt
hook_keeps "a backed-up file overwritten and not committed"
run --delete >/dev/null
[ -d "$backups/old" ] || fail "--delete removed a backup beside an uncommitted change"
git checkout -q file.txt

git checkout -q -b side
echo side >side.txt
git add side.txt
GIT_COMMITTER_DATE="@$((cutoff - 3600)) +0000" git commit -q -m side
git checkout -q main
hook_keeps "an older commit on a side branch, on no remote"

printf '#!/bin/sh\nexit 1\n' >"$work/remote.git/hooks/pre-receive"
chmod +x "$work/remote.git/hooks/pre-receive"
git push -q origin side 2>/dev/null && fail "the remote took a push it should have rejected"
hook_keeps "a push the remote rejected"
rm "$work/remote.git/hooks/pre-receive"
git push -q origin side

git checkout -q --detach
echo detached >>file.txt
GIT_COMMITTER_DATE="@$((cutoff - 3600)) +0000" git commit -q -am detached
hook_keeps "an older commit on a detached HEAD"
git checkout -q main

echo newer >>file.txt
git commit -q -am newer
said=$(run --hook) || fail "the hook did not exit 0: $said"
[ -d "$backups/old" ] && fail "a newer unpushed commit held back the old backup: $said"
[ -d "$backups/recent" ] || fail "the recent backup was removed"
[ "$(printf '%s\n' "$said" | wc -l)" -eq 1 ] || fail "the hook said more than one line: $said"
case $said in *"loose files left alone: 1"*) ;; *) fail "the hook did not mention the loose file: $said" ;; esac
[ -f "$backups/loose.txt" ] || fail "the loose file was removed"

said=$(run)
case $said in *"nothing to remove"*) ;; *) fail "a dry run with nothing to remove printed the wrong message: $said" ;; esac

# On macOS, find has no -printf. The script must stop there and print an error.
mkdir "$work/bsd"
cat >"$work/bsd/find" <<'SH'
#!/bin/sh
for arg in "$@"; do
    [ "$arg" = -printf ] && { echo "find: -printf: unknown primary" >&2; exit 1; }
done
exec /usr/bin/find "$@"
SH
chmod +x "$work/bsd/find"
said=$(PATH="$work/bsd:$PATH" sh "$script" --delete 2>&1)
status=$?
case $said in *"GNU find"*) ;; *) fail "without GNU find, the script printed the wrong message: $said" ;; esac
[ "$status" -eq 2 ] || fail "without GNU find it exited $status, not 2"

[ "$failures" -eq 0 ] || exit 1
echo "test-clean-backups: ok"
