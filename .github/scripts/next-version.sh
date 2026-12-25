#!/usr/bin/env bash
# Prints the version to release: the one in Cargo.toml if it has no tag yet,
# otherwise the next patch version that has none.
set -euo pipefail

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
while git rev-parse -q --verify "refs/tags/v$version" >/dev/null; do
  version="${version%.*}.$((${version##*.} + 1))"
done
echo "$version"
