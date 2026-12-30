#!/bin/bash
# build.sh: tests, then race/race.wasm and demo/demo.wasm. Needs blood on the path and BLOOD_WASM_LD pointing at an LLVM wasm-ld.
set -e -o pipefail; cd "$(dirname "$0")"
blood test 2>&1 | tail -${1:-3}
for p in race demo; do blood build $p --target wasm32-unknown-unknown --emit cdylib -o $p/$p.wasm; done
