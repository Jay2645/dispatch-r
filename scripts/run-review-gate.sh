#!/bin/sh
# The git hooks and the Claude Code (https://claude.com/product/claude-code)
# hooks call this script to run scripts/review-gate.py. The copy that runs comes
# from the last commit, never from the working copy. Arguments go to the gate
# unchanged, and its opening comment lists them.
#
# The gate decides what may be committed, so the copy that runs is one that was
# itself reviewed. A half-edited working copy would otherwise refuse every
# commit (and, through the guard, every command), and an unreviewed edit could
# weaken the gate that is meant to catch it.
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
# pre-commit can also run a pinned hook from a hook repository. The gate would
# then live in a repository of its own, and every change to the gate would need
# a new `rev:` here. A plain `git show HEAD:... | python3 -` is not enough
# either. When the gate is missing, python3 runs an empty script and reports
# success. The `&&` above and the check below make a missing copy a failure.
#
# Before the gate is first committed, the staged copy runs. That copy is part of
# the change under review, and the reviewer has read it. If git has no copy of
# the gate, Claude Code cannot commit or push, and the `record` command fails.
#
# The guard is a Claude Code PreToolUse hook. When the guard breaks, it must not
# lock a session out, and it must not let an unreviewed commit through. When the
# gate cannot run or crashes during `guard`, this script looks for the word
# "commit" or "push" in the input of the tool call. The script refuses a call
# that has either word, and lets every other call through. Some harmless calls
# are refused too. While the guard is broken, refusing too much is safer than
# refusing too little. The refusal has the same format as one from the gate.
#
# This script changes no file. The gate writes a record for each review, and for
# each reviewed change that git moved to a newer main. `record --dry-run` shows
# what `record` would write.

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
