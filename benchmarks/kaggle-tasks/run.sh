#!/bin/sh
# Harbor-style task runner: sh benchmarks/kaggle-tasks/run.sh <slug> <solution.phy>
# Exit 0 = candidate passes the task's public checks.
set -u
if [ "$#" -ne 2 ]; then
  echo "usage: sh benchmarks/kaggle-tasks/run.sh <slug> <solution.phy>" >&2
  exit 2
fi
SLUG="$1"
SOLUTION="$2"
TASK="benchmarks/kaggle-tasks/$SLUG"
if [ ! -f "$TASK/tests.sh" ]; then
  echo "unknown task: $SLUG" >&2
  exit 2
fi
if [ ! -f "$SOLUTION" ]; then
  echo "missing solution: $SOLUTION" >&2
  exit 2
fi
# Prefer a local Elan toolchain when present (eval image has it on PATH).
if [ -d "$HOME/.elan/bin" ]; then
  PATH="$HOME/.elan/bin:$PATH"
fi
export SOLUTION
sh "$TASK/tests.sh"
