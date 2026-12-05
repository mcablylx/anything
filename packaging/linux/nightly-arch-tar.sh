#!/usr/bin/env bash
# Stage the Anything Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.anything-nightly"
mv "$stage/bin/anything" "$stage/bin/.anything-nightly/anything"
cp "$here/nightly-arch-launch.sh" "$stage/bin/anything"
chmod 755 "$stage/bin/anything"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
