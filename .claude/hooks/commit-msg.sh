#!/bin/sh
# git commit-msg hook: enforces the mise commit format. Install: ln -s ../../.claude/hooks/commit-msg.sh .git/hooks/commit-msg
# Format: title (<=50) / blank / body paragraphs / Plan: <feature|none> / Step: <n|-> / [Status: a -> b] / blank / Co-Authored-By: Claude ...
msg=$(grep -v '^#' "$1")
case $msg in Merge\ *|Revert\ *|fixup!*|squash!*) exit 0;; esac
err=
bad() { err="$err  - $1
"; }
title=$(printf '%s\n' "$msg" | sed -n 1p)
[ -n "$title" ] || bad "empty title"
[ ${#title} -le 50 ] || bad "title is ${#title} chars, max 50"
[ -z "$(printf '%s\n' "$msg" | sed -n 2p)" ] || bad "line 2 must be blank"
body=$(printf '%s\n' "$msg" | sed -n '3,$p' | grep -vE '^(Plan|Step|Status|Co-Authored-By):' | grep -c '[^[:space:]]')
[ "$body" -gt 0 ] || bad "missing body: short paragraphs saying what was done"
plan=$(printf '%s\n' "$msg" | sed -n 's/^Plan: *//p' | head -1)
step=$(printf '%s\n' "$msg" | sed -n 's/^Step: *//p' | head -1)
status=$(printf '%s\n' "$msg" | sed -n 's/^Status: *//p' | head -1)
printf '%s\n' "$plan" | grep -qE '^([a-z0-9][a-z0-9-]*|none)$' || bad "need 'Plan: <feature>' (plan filename without todo-/review-/done- and .md) or 'Plan: none'"
if [ "$plan" != none ] && [ -n "$plan" ]; then
  cur=$(ls "${CLAUDE_PROJECT_DIR:-.}"/docs/plans/*-"$plan".md 2>/dev/null | head -1)
  [ -n "$cur" ] || bad "no plan docs/plans/*-$plan.md"
  printf '%s\n' "$step" | grep -qE '^([0-9]+|-)$' || bad "need 'Step: <n>' (the plan step this commit completes, or '-')"
  if [ -n "$status" ]; then
    printf '%s\n' "$status" | grep -qE '^(todo|review|done) -> (todo|review|done)$' || bad "Status must look like 'todo -> review'"
    to=${status##* }; [ -z "$cur" ] || case ${cur##*/} in "$to"-*) ;; *) bad "Status says $to but the plan file is ${cur##*/}";; esac
  fi
fi
printf '%s\n' "$msg" | grep -qiE '^Co-Authored-By: .*claude.* <.+>$' || bad "need a 'Co-Authored-By: Claude ... <email>' line"
[ -z "$err" ] && exit 0
printf 'commit message rejected:\n%sFormat:\n  <title, max 50 chars>\n\n  <what was done, short paragraphs>\n\n  Plan: <feature|none>\n  Step: <n|->\n  Status: todo -> review   (only if this commit switched it)\n\n  Co-Authored-By: Claude <noreply@anthropic.com>\n' "$err" >&2
exit 1
