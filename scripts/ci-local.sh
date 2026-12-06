#!/usr/bin/env bash
set -euo pipefail

echo "Running local CI checks..."

make preflight
make makefile-check
make dockerfile-lint
make build

if command -v shellcheck >/dev/null 2>&1; then
  find bin scripts -maxdepth 2 -type f \
    ! -name "*.py" \
    ! -name "*.md" \
    -print0 | xargs -0 -r shellcheck
else
  echo "WARNING: shellcheck not installed"
fi

if command -v yamllint >/dev/null 2>&1; then
  yamllint .
else
  echo "WARNING: yamllint not installed"
fi

echo "Local CI checks complete"
