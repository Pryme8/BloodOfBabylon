#!/bin/bash
# npm/stage.sh: builds the starter and lays the npm package out in build/npm; then `npm publish build/npm`.
set -e; cd "$(dirname "$0")/.."
blood build starter --release --target wasm32-unknown-unknown --emit cdylib -o starter/starter.wasm
if [ -d build/npm ]; then rm -r build/npm; fi
mkdir -p build/npm/npm
cp -r bob web starter LICENSE package.lock build/npm/
cp npm/bob.mjs build/npm/npm/; cp npm/README.md npm/package.json build/npm/
