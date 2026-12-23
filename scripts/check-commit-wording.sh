#!/bin/sh
# Checks the wording of a commit message with Vale (https://vale.sh/). When an
# LLM agent writes a commit message, the message has to follow the same wording
# rules as our Markdown documents. You can name a project in the summary without
# a link. If the body names the project too, add the link there. Git writes some
# lines itself, such as "Merge branch 'main'". The script skips those lines and
# the credit lines, such as "Co-Authored-By: Sam". To run the script, install
# Vale and use this command from the repository root:
#
#     sh scripts/check-commit-wording.sh message.txt
#
# Vale comes with a similar hook, vale-commit-msg. That hook joins the summary to
# the body. If the body starts with the last words of the summary, the hook
# reports a repeated phrase by mistake.
#
# Our commit hook runs this script with --agents-only. With that option, the
# script only checks messages from LLM agents. To tell whether an agent is
# committing, the script looks for CLAUDE_CODE_CHILD_SESSION=1. Claude Code
# (https://claude.com/product/claude-code) sets that variable for every command
# it runs.

set -u
if [ "${1:-}" = --agents-only ]; then
    [ "${CLAUDE_CODE_CHILD_SESSION:-}" = 1 ] || exit 0
    shift
fi

if [ ! -f "${1:-}" ] || [ ! -r "$1" ]; then
    echo "check-commit-wording: cannot read the commit message: ${1:-no file given}" >&2
    exit 2
fi

written_by_git='Merge (branch|branches|remote-tracking|tag|commit|pull request) |(amend|fixup|squash)! |(Revert|Reapply) "'
sed '/^. -* >8 -*$/,$d' "$1" |
    git stripspace --strip-comments |
    sed -E "1{/^($written_by_git)/d;s/^/# /;}" |
    grep -vE '^(This reverts commit |changes made to [0-9a-f]+\.$|[A-Za-z-]+-[Bb]y:[[:space:]])' |
    vale --output=line --path=commit-message.md
