#!/usr/bin/env bash
# Stop: on every Nth distinct working-tree state (MISE_QA_EVERY, default 3), ask for a quick QA pass. Never loops.
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
grep -q '"stop_hook_active": *true' && exit 0
s=$(git status --porcelain 2>/dev/null)
[ -z "$s" ] && exit 0
h=$( { echo "$s"; git diff HEAD 2>/dev/null; } | { sha1sum 2>/dev/null || shasum 2>/dev/null || cksum; } | cut -d' ' -f1)
[ "$h" = "$(cat .claude/.qa-stamp 2>/dev/null)" ] && exit 0
echo "$h" > .claude/.qa-stamp
n=$(( $(cat .claude/.qa-count 2>/dev/null || echo 0) + 1 ))
if [ "$n" -lt "${MISE_QA_EVERY:-3}" ]; then echo "$n" > .claude/.qa-count; exit 0; fi
echo 0 > .claude/.qa-count
echo "Run subagent qa-quick on the changes. It only reports. Delegate each issue it finds to subagent fixer." >&2
exit 2
