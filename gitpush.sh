#!/usr/bin/env bash
set -euo pipefail

msg="${1:-$(date '+%Y-%m-%d %H:%M')}"

git add -A

if git diff --cached --quiet; then
  echo "Nothing to commit"
else
  git commit -m "$msg"
fi

git push
