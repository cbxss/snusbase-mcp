#!/usr/bin/env bash
# Prints true if the code has changed since the newest version tag, else false.
set -euo pipefail

latest=$(git tag --list 'v*' --sort=-v:refname | sed -n 1p)
if [ -n "$latest" ] && git diff --quiet "$latest" HEAD -- src Cargo.toml Cargo.lock; then
  echo false
else
  echo true
fi
