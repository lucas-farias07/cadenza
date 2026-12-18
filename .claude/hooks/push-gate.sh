#!/usr/bin/env bash
# PreToolUse(Bash): before git push, make the agent ask the user about qa-deep (once per HEAD).
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
python3 -c 'import json,sys;print(json.load(sys.stdin).get("tool_input",{}).get("command",""))' | grep -Eq '(^|[;&| ])git +push' || exit 0
h=$(git rev-parse HEAD 2>/dev/null)
[ "$h" = "$(cat .claude/.push-stamp 2>/dev/null)" ] && exit 0
echo "$h" > .claude/.push-stamp
echo "Before pushing, ask the user (AskUserQuestion) whether to run subagent qa-deep first. If yes, run it and delegate issues to fixer. Then retry the push." >&2
exit 2
