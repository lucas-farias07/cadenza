#!/bin/sh
# git pre-commit hook: runs Lint, Check, Test from AGENTS.md so every commit is working.
# Install: ln -s ../../.claude/hooks/pre-commit.sh .git/hooks/pre-commit
root=$(git rev-parse --show-toplevel) && cd "$root" || exit 0
# Secrets: block secret-looking files and high-signal key patterns in staged changes.
bad=$(git diff --cached --name-only --diff-filter=ACM | grep -E '(^|/)(\.env(\.[^/]*)?|id_rsa|id_ed25519|[^/]*\.(pem|key|p12|pfx))$' | grep -Ev '\.env\.(example|sample|template)$')
hit=$(git diff --cached -U0 | grep -E '^\+' | grep -E 'AKIA[0-9A-Z]{16}|-----BEGIN [A-Z ]*PRIVATE KEY-----|ghp_[A-Za-z0-9]{36}|sk-[A-Za-z0-9]{32,}|xox[baprs]-[A-Za-z0-9-]{10,}' | cut -c1-60 | head -3)
if [ -n "$bad$hit" ]; then
  printf 'pre-commit: possible secret staged, commit blocked.\n%s\n%s\n' "$bad" "$hit" >&2
  echo "Unstage it (git restore --staged <file>), add it to .gitignore, load it from the environment. If it is a false positive, ask the user. Never use --no-verify." >&2
  exit 1
fi
[ -f AGENTS.md ] || exit 0
git diff --cached --quiet && exit 0
# Docs-only commit: nothing to lint or test.
git diff --cached --name-only | grep -qvE '(^docs/|\.md$)' || exit 0
for k in Lint Check Test; do
  cmd=$(sed -n "s/^- $k[^:]*: \`\(.*\)\`[^\`]*\$/\1/p" AGENTS.md | head -1)
  case $cmd in ''|'<'*|none*|None*) continue;; esac
  out=$(sh -c "$cmd" 2>&1) || { printf 'pre-commit: %s failed (%s)\n%s\n' "$k" "$cmd" "$(printf '%s\n' "$out" | tail -30)" >&2; echo "Fix it and commit again. Never use --no-verify." >&2; exit 1; }
done
exit 0
