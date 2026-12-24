#!/bin/sh
# Runs a command if an LLM agent works in this clone. If a person works here,
# the script skips the command and exits with status 0. The commit hooks that
# are only for agents use this script:
#
#     sh scripts/run-for-agents.sh python3 scripts/check-commit-form.py FILE
#
# Any LLM agent can turn those hooks on in its own clone with this command:
#
#     git config dispatchr.agent true
#
# Claude Code (https://claude.com/product/claude-code) can skip that step,
# because it sets CLAUDE_CODE_CHILD_SESSION=1 for every command it runs. With any
# other LLM tool, use the git setting.

set -u
if [ "${CLAUDE_CODE_CHILD_SESSION:-}" = 1 ]; then
    exec "$@"
fi

# If git cannot read dispatchr.agent as true or false, git prints an error.
agent=$(git config --type=bool --default=false --get dispatchr.agent) || exit 1
[ "$agent" = true ] || exit 0
exec "$@"
