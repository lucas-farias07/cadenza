#!/usr/bin/env bash
# PostToolUse: lint the edited file. Exit 2 feeds errors back to the agent.
f=$(python3 -c 'import json,sys;print(json.load(sys.stdin).get("tool_input",{}).get("file_path",""))')
[ -f "$f" ] || exit 0
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
out=; bad=0
run() { out=$("$@" 2>&1) || bad=1; }
case "$f" in
  *.js|*.jsx|*.ts|*.tsx|*.mjs)
    if [ -x node_modules/.bin/eslint ]; then run node_modules/.bin/eslint "$f"
    else case "$f" in *.js|*.mjs) run node --check "$f";; esac; fi;;
  *.py) if command -v ruff >/dev/null; then run ruff check "$f"; else run python3 -m py_compile "$f"; fi;;
  *.sh) run bash -n "$f";;
  *.json) run python3 -m json.tool "$f";;
  *.tla)  # SANY parse/semantic check; skipped if java or the jar is missing
    j=${TLA2TOOLS:-.claude/tla2tools.jar}
    if [ -f "$j" ] && command -v java >/dev/null; then
      out=$(java -cp "$j" tla2sany.SANY "$f" 2>&1); echo "$out" | grep -Eqi 'error' && bad=1
    fi;;
  */docs/formal/lean/*.lean)  # elaborate this file only; `sorry` is a warning here, qa-deep rejects it
    if command -v lake >/dev/null; then
      run bash -c 'cd "$1" && lake env lean "$2"' _ "$PWD/docs/formal/lean" "$(case $f in /*) echo "$f";; *) echo "$PWD/$f";; esac)"
    fi;;
esac
[ $bad -ne 0 ] && { echo "lint failed: $f" >&2; echo "$out" | head -15 | cut -c1-200 >&2; exit 2; }
exit 0
