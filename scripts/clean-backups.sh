#!/bin/sh
# Removes old backups: the folders in the backups folder beside the repository
# (for a repository in projects/dispatch-r, that is projects/dispatch-r-backups).
# Copies are kept there, outside the repository, before a file is overwritten
# or deleted, so they can never be committed by accident.
#
# Each backup is a new folder of its own, named for the date and what it
# protects (2026-11-27-check-scripts, say). Anything added to an existing
# folder keeps that folder alive, so one folder used for everything never ages
# out. A file lying loose in the backups folder is reported, never removed.
#
# A backup folder is removed only when all of these hold:
#
#   - nothing in it has changed for 14 days;
#   - no tracked file has an uncommitted change (`git diff HEAD` is empty),
#     since a backup may hold the only copy of what that file was;
#   - every commit made before the backup, on any branch or a detached HEAD,
#     is on a remote, as the remote-tracking branches stand now, so a push
#     that failed counts for nothing. A commit made after the backup does not
#     hold it back.
#
# Copies of files git has never tracked are not protected past 14 days; the
# machine's own backups are what cover those. Times are change times, not
# modification times, because `cp -a` keeps a copied file's old modification
# time; a backup was made when the newest thing in it was. Needs GNU find.
#
#     sh scripts/clean-backups.sh            # lists what it would remove
#     sh scripts/clean-backups.sh --delete   # removes it
#     sh scripts/clean-backups.sh --hook     # removes it; prints one line, exits 0
#
# The pre-commit framework runs --hook after every commit
# (.pre-commit-config.yaml, stage post-commit), so a hook run never fails.
#
# Why our own: tmpreaper, tmpwatch, and systemd-tmpfiles remove old files on a
# timer, but none of them knows whether the work a backup protects has been
# committed and pushed, which is the whole condition here.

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

# Stops with a reason: on the error output with the given status, or, as a
# hook, as its one line of output with status 0.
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
# The commit time (seconds since 1970) of each commit, on a branch or the
# checked-out one, that is on no remote.
if ! unpushed=$(git -C "$root" log --branches HEAD --not --remotes --format=%ct); then
    stop 2 "could not list the commits not on a remote; nothing was removed"
fi

# True if a commit not on any remote was made before the given time.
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
