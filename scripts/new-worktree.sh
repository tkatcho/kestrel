#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -lt 2 ]; then
  echo "Usage: ./scripts/new-worktree.sh <TASK-ID> <slug> [base-branch]"
  echo "Example: ./scripts/new-worktree.sh M1-02 sqlite-store"
  exit 1
fi

TASK_ID="$1"
SLUG="$2"
BASE_BRANCH="${3:-main}"

REPO_ROOT="$(git rev-parse --show-toplevel)"
PARENT_DIR="$(dirname "$REPO_ROOT")"
TASK_LOWER="$(echo "$TASK_ID" | tr '[:upper:]' '[:lower:]')"
BRANCH_NAME="feat/${TASK_LOWER}-${SLUG}"
WORKTREE_PATH="${PARENT_DIR}/kestrel-wt-${TASK_ID}"

if [ -e "$WORKTREE_PATH" ]; then
  echo "Error: Worktree path already exists: $WORKTREE_PATH" >&2
  exit 1
fi

git fetch origin --prune >/dev/null 2>&1 || true

BASE_REF="$BASE_BRANCH"
if git rev-parse --verify "origin/${BASE_BRANCH}" >/dev/null 2>&1; then
  BASE_REF="origin/${BASE_BRANCH}"
fi

echo "Creating worktree '${WORKTREE_PATH}' on branch '${BRANCH_NAME}' from '${BASE_REF}'..."
git worktree add -b "$BRANCH_NAME" "$WORKTREE_PATH" "$BASE_REF"

cat <<EOF

Worktree ready!
  Path:   ${WORKTREE_PATH}
  Branch: ${BRANCH_NAME}

Next steps:
  Claude Code:  cd "${WORKTREE_PATH}" && claude
                then run: /kestrel-work ${TASK_ID}
  Antigravity:  Open "${WORKTREE_PATH}" and say: Build ${TASK_ID}
EOF
