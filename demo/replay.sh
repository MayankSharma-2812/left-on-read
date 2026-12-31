#!/bin/sh
# Run from any checkout with both demo commits. No working files change.
set -eu
cd "$(dirname "$0")/.."
fixed=demo/tidy-storage-keys
if ! git rev-parse --verify --quiet "refs/heads/$fixed" >/dev/null; then
    fixed=origin/demo/tidy-storage-keys
fi
git rev-parse --verify "$fixed~2" >/dev/null
cargo build --locked --quiet
for step in 1 0; do
    status=0
    target/debug/left-on-read --base "$fixed~2" --head "$fixed~$step" || status=$?
    test "$status" = "$step"
done
