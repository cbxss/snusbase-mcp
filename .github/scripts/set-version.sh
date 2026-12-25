#!/usr/bin/env bash
# Sets the crate version in Cargo.toml and Cargo.lock. Uses perl because it
# behaves the same on the Linux, macOS and Windows runners.
set -euo pipefail

export VERSION="$1"
perl -0pi -e 's/^version = "[^"]*"/version = "$ENV{VERSION}"/m' Cargo.toml
perl -0pi -e 's/(name = "snusbase-mcp"\r?\nversion = )"[^"]*"/$1"$ENV{VERSION}"/' Cargo.lock
