#!/bin/sh
# Deletes old backups. If the repository is in projects/dispatch-r, its backups
# are in projects/dispatch-r-backups. Before you overwrite or delete a file, put
# a copy there. Git cannot commit a copy that is outside the repository.
#
# Make a new folder for each backup. Put the date and the subject in its name,
# as in 2026-11-27-check-scripts. The script lists any loose files in the
# backups folder and leaves them alone.
#
# The script deletes a backup folder only under these conditions:
#
#   - nothing in it has changed for 14 days;
#   - `git diff HEAD` shows no changes;
#   - every local commit older than the backup has been pushed.
#
# If you have uncommitted changes, a backup may hold the only copy of your
# earlier work. The script checks the commits on every branch and on a detached
# HEAD. To see what has been pushed, the script reads the remote-tracking
# branches. A push that fails leaves them unchanged.
#
# A backup may hold a file that git has never tracked. The script deletes that
# file with the rest of the folder. If you need the file for more than 14 days,
# save a second copy somewhere else. Adding a file to an old backup folder
# restarts its 14 days.
#
# The script finds the newest change time (ctime) in a backup folder and counts
# the 14 days from there. The modification time would be wrong, because `cp -a`
# copies it from the original file. The script needs GNU find.
#
#     sh scripts/clean-backups.sh            # lists the backups it would delete
#     sh scripts/clean-backups.sh --delete   # deletes the old backups
#     sh scripts/clean-backups.sh --hook     # deletes the old backups and prints one line
#
# The post-commit hook in .pre-commit-config.yaml runs this script with --hook
# when an LLM agent commits. With --hook, the script always exits with status 0.
#
# tmpreaper, tmpwatch, and systemd-tmpfiles also delete old files. We wrote our
# own script because it has to check git before it deletes a backup.

set -u

DAYS=14

hook=no
case ${1:-} in
"" | --dry-run) delete=no ;;
--delete) delete=yes ;;
--hook)
    delete=yes
    hook=yes
    ;;
*)
    echo "usage: sh scripts/clean-backups.sh [--dry-run | --delete | --hook]" >&2
    exit 2
    ;;
esac

# Prints the reason in $2 and stops. In a hook, the reason is the one line of
# output, and the status is 0. Otherwise the reason goes to the error output,
# and the status is $1.
stop() {
    if [ "$hook" = yes ]; then
        echo "clean-backups: $2"
        exit 0
    fi
    echo "clean-backups: $2" >&2
    exit "$1"
}

if ! root=$(git rev-parse --show-toplevel 2>/dev/null); then
    stop 2 "run this inside the git repository"
fi
if ! find "$root" -maxdepth 0 -printf '' 2>/dev/null; then
    stop 2 "needs GNU find (for -printf); nothing was removed"
fi
backups="$root-backups"
if [ ! -d "$backups" ]; then
    stop 0 "no backups folder at $backups; nothing to do"
fi

if ! changed=$(git -C "$root" diff --name-only HEAD); then
    stop 2 "could not list the uncommitted changes; nothing was removed"
fi
if [ -n "$changed" ]; then
    stop 0 "kept every backup: a tracked file has an uncommitted change"
fi
# The commit time (seconds since 1970) of each commit that is on a branch or
# checked out but on no remote.
if ! unpushed=$(git -C "$root" log --branches HEAD --not --remotes --format=%ct); then
    stop 2 "could not list the commits not on a remote; nothing was removed"
fi

# True if a commit that is on no remote was made before the time in $1.
unpushed_before() {
    for time in $unpushed; do
        [ "$time" -lt "$1" ] && return 0
    done
    return 1
}

cutoff=$(($(date +%s) - DAYS * 86400))
removed=0
kept=0
loose=0
for folder in "$backups"/*; do
    [ -e "$folder" ] || continue
    if [ ! -d "$folder" ]; then
        loose=$((loose + 1))
        [ "$hook" = yes ] || echo "$folder: not in a folder; never removed"
        continue
    fi
    made=$(find "$folder" -printf '%C@\n' | sort -n | tail -n 1)
    made=${made%.*}
    [ "$made" -lt "$cutoff" ] || continue
    if unpushed_before "$made"; then
        kept=$((kept + 1))
        [ "$hook" = yes ] || echo "kept $folder: a commit made before it is on no remote"
        continue
    fi
    if [ "$delete" = no ]; then
        removed=$((removed + 1))
        echo "would remove $folder"
        continue
    fi
    rm -rf -- "$folder"
    if [ -e "$folder" ]; then
        stop 1 "could not remove $folder"
    fi
    removed=$((removed + 1))
    [ "$hook" = yes ] || echo "removed $folder"
done

if [ "$hook" = yes ]; then
    echo "clean-backups: old backups removed: $removed; kept for an unpushed commit: $kept; loose files left alone: $loose"
    exit 0
fi
if [ "$removed" -eq 0 ]; then
    echo "clean-backups: nothing to remove"
fi
