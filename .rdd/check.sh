#!/bin/sh
# Checks this repository's RDD artifacts with the checker built from its source.
# Other projects get templates/rdd/.rdd/check.sh, which uses a fixed revision.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
exec cargo run --quiet --manifest-path "$root/Cargo.toml" -- "$@" "$root"
