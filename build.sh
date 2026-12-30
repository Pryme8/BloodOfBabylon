#!/bin/bash
# build.sh: tests, then race/race.wasm. Needs blood on the path and BLOOD_WASM_LD pointing at an LLVM wasm-ld.
set -e -o pipefail; cd "$(dirname "$0")"
blood test 2>&1 | tail -${1:-3}
blood build race --target wasm32-unknown-unknown --emit cdylib -o race/race.wasm
