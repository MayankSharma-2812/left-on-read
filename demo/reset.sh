#!/bin/sh
set -eu
cd "$(dirname "$0")"
echo "Open http://127.0.0.1:8040 and choose Reset demo. Reload after switching commits."
exec python3 -m http.server --bind 127.0.0.1 8040
