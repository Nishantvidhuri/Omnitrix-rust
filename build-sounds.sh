#!/usr/bin/env bash
# ./build-sounds.sh [sounds|aliens|aliens2|aliens3|extra]: builds a sound file from soundpack/<kind>.bin (written by the Studio) and writes dist/<kind>-vN.wp2app. It carries
# Xenoshift's name, so the watch keeps the sounds for Xenoshift; Xenoshift itself is installed after it.
set -euo pipefail
kind=${1:-sounds}; case $kind in sounds|aliens|aliens2|aliens3|extra) ;; *) exit 2;; esac
export WP2_PACK=$kind
cd "$(dirname "$0")"; root=$PWD
export PATH="$HOME/.cargo/bin:$PATH" PYTHONPATH="$root/sdk/src"
unset WP2_ICON
./setup.sh
elf=soundpack/target/thumbv7em-none-eabi/release/soundpack; rm -f "$elf"
(cd soundpack && cargo build -q --release)
"$(find "$(rustc --print sysroot)" -name llvm-objcopy | head -1)" -O binary --set-section-flags .data=alloc,load,contents "$elf" soundpack/target/soundpack.bin
name=$kind; [ "$kind" = extra ] && name=shapes
v=$(($(cat app/VERSION) + 1)); tmp=soundpack/target/new.wp2app; rm -f "$tmp"
studio/.venv/bin/python -c 'import sys; from wp2apps.cli import main; sys.exit(main())' pack soundpack/target/soundpack.bin --elf "$elf" --name xenoshift --version "$v" --output "$tmp" >/dev/null
mkdir -p dist/old; find dist -maxdepth 1 -name "$name-*.wp2app" -exec mv {} dist/old/ \;
mv "$tmp" "dist/$name-v$v.wp2app"; echo "$v" > app/VERSION; echo "SOUNDS v$v"
