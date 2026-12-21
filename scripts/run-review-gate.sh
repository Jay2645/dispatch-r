#!/bin/sh
# Runs the review gate (scripts/review-gate.py) for git's hooks and Claude
# Code's hooks, taking the gate from the last commit rather than the working
# copy. Arguments go to the gate unchanged; see its opening comment.
#
# Why the committed copy: the gate decides what may be committed, so the copy
# that runs is one that was itself reviewed. A half-edited working copy would
# otherwise refuse every commit (and, through the guard, every command), and
# an unreviewed edit could weaken the very gate meant to catch it.
#
# An unreviewed edit to this file could weaken the gate too, so no hook runs it
# from the working copy. Every hook runs it with this command, REPOSITORY being
# the repository's folder (`.` in .pre-commit-config.yaml):
#
#     sh -c 'w=$(git -C "$0" show HEAD:scripts/run-review-gate.sh 2>/dev/null || git -C "$0" show :scripts/run-review-gate.sh) && exec sh -c "$w" "$0/scripts/run-review-gate.sh" "$@"' REPOSITORY check-commit
#
# The guard's hook adds `|| true`, so a shell error never reads as a refusal.
# scripts/tests/test-review-gate-callers.py checks that every known hook uses
# exactly this form.
#
# Why this instead of something standard: pre-commit's own way to run a
# pinned, reviewed hook is a hook repository with a `rev:`, which would put
# the gate in a separate repository and need a rev bump for every change to
# it. A plain `git show HEAD:... | python3 -` cannot tell a missing gate from
# one that passed, since python3 runs an empty script happily; the `&&` above
# and the check below make a missing copy a failure.
#
# Before the gate is first committed, the staged copy runs: it is part of the
# tree under review, so the commit that adds the gate is judged by the copy
# its reviewer read. With no gate in either, the record command fails, and so
# do check-commit and check-push for Claude Code. The guard refuses only
# commits and pushes, as below.
#
# The guard (a Claude Code PreToolUse hook) must not lock a session out when
# it breaks, nor let an unreviewed commit through. So if the gate cannot run
# or crashes during `guard`, any tool call whose input has the word "commit"
# or "push" is refused with the same decision the gate prints, and everything
# else goes through. The match is broad on purpose: while the guard is
# broken, refusing too much is the safe side.
#
# This script only reads; the gate's `record --dry-run` shows what it would
# write.

set -u
cd "$(dirname "$0")/.." || exit 1
gate=scripts/review-gate.py

# The commit and push checks are for LLM agents. Claude Code sets
# CLAUDE_CODE_CHILD_SESSION=1 for the commands its tools and hooks run, so a
# commit or push it makes is checked, and one a person makes is not.
case ${1:-} in
check-commit | check-push)
    [ "${CLAUDE_CODE_CHILD_SESSION:-}" = 1 ] || exit 0
    ;;
esac

# Prints the committed gate, or the staged one before the first commit of it.
gate_source() {
    git show "HEAD:$gate" 2>/dev/null || git show ":$gate" 2>/dev/null
}

if [ "${1:-}" != guard ]; then
    if ! source=$(gate_source); then
        echo "review-gate: no committed or staged $gate to run" >&2
        exit 1
    fi
    exec python3 -c "$source" "$@"
fi

event=$(cat)
if source=$(gate_source) && printf '%s' "$event" | python3 -c "$source" "$@"; then
    exit 0
fi
if printf '%s' "$event" | grep -Eq '(^|[^A-Za-z])(commit|push)([^A-Za-z]|$)'; then
    reason="review-gate: the guard could not run, so git commit and push are refused until it is fixed."
    printf '{"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny", "permissionDecisionReason": "%s"}}\n' "$reason"
fi
exit 0
