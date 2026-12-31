#!/bin/sh
# Checks this project's RDD artifacts. Installed by rdd-metamodel.
# Usage: sh .rdd/check.sh [--status]
# The checker is built once per revision and then reused from the cache.
set -eu

revision=@RDD_REVISION@
source_url=${RDD_METAMODEL_URL:-https://github.com/smowheer/rdd-metamodel}

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cache=${XDG_CACHE_HOME:-$HOME/.cache}/rdd-checker/$revision
checker=$cache/bin/rdd-checker

if [ ! -x "$checker" ]; then
    if ! command -v cargo >/dev/null 2>&1; then
        echo "RDD artifacts were NOT checked: building the checker needs Rust (https://rustup.rs)." >&2
        exit 3
    fi
    echo "Building the RDD checker (first run only)..." >&2
    # Build outside the project, so that its Rust settings do not apply.
    (cd / && cargo install --quiet --locked --git "$source_url" --rev "$revision" \
        --root "$cache" rdd-checker) >&2
fi

exec "$checker" "$@" "$root"
