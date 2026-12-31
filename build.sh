#!/bin/bash
# build.sh: tests, race/race.wasm, demo/demo.wasm and starter/starter.wasm, all at once. Fails if any of them does.
# Needs blood on the path and BLOOD_WASM_LD pointing at an LLVM wasm-ld.
set -e -o pipefail; cd "$(dirname "$0")"
jobs=()
(blood test 2>&1 | tail -${1:-3}) & jobs+=($!)
for p in race demo starter; do blood build $p --target wasm32-unknown-unknown --emit cdylib -o $p/$p.wasm & jobs+=($!); done
for j in "${jobs[@]}"; do wait $j; done
