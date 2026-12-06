#!/usr/bin/env bash
set -euo pipefail

echo "Running local CI checks..."

make preflight
make makefile-check
make dockerfile-lint
make build

make lint
make tools-check
make monitoring-check

echo "Local CI checks complete"
