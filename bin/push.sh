#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $# -ne 1 || -z "$1" ]]; then echo "Usage: $0 \"commit message\""; exit 1; fi
if ! git diff --cached --quiet; then git commit -m "$1"; fi
git push
