#!/bin/bash
set -e
shopt -s nullglob

# work relative to this script's folder (tests/), wherever it's run from
cd "$(dirname "$0")"

# rom folder for the final compilations
mkdir -p rom

for asm in asm/*.asm; do
    name="$(basename "$asm" .asm)"
    rgbasm -o "rom/$name.o" "$asm"
    rgblink -x -o "rom/$name.bin" "rom/$name.o"
done
