#!/bin/bash
# parity.sh [folder of Babylon Lite]: has Lite gained or changed anything PARITY.md does not know of? Needs blood on the path, as build.sh does.
set -e -o pipefail; cd "$(dirname "$0")"
lite=${1:-../Babylon-Lite}; mkdir -p build
# fetch alone: whatever is checked out there stays as it is
git -C "$lite" fetch -q origin
git -C "$lite" show origin/master:docs/lite/02-feature-comparison.md > build/lite-features.md
echo "Babylon Lite $(git -C "$lite" log -1 --format='%h, %cs' origin/master)"
blood run parity -- PARITY.md build/lite-features.md
