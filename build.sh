#!/usr/bin/env bash
# Tests Xenoshift, builds it for the watch and writes dist/omnitrix-vN.wp2app, N the next version number.
set -euo pipefail
cd "$(dirname "$0")"; root=$PWD
export PATH="$HOME/.cargo/bin:$PATH" PYTHONPATH="$root/sdk/src" WP2_ICON="$root/app/icon.wp2icon"
host=$(rustc -vV | sed -n 's/^host: //p')
./setup.sh
# the shapes file holds the drawings the app reads from the watch's storage; the Studio builds it itself
ls dist/shapes-*.wp2app >/dev/null 2>&1 || ./build-sounds.sh extra >/dev/null
log=$(mktemp); trap 'rm -f "$log"' EXIT
(cd app && cargo test -q --target "$host" --target-dir target/test) >"$log" 2>&1 || { grep -E "^error|panicked|FAILED" -A3 "$log" | head -20; echo "The app's tests failed."; exit 1; }
grep "test result" "$log"
rm -f app/target/thumbv7em-none-eabi/release/xenoshift # never package an old one
(cd app && cargo build -q --release) >"$log" 2>&1 || {
  over=$(sed -n "s/.*overflowed by \([0-9]*\) bytes.*/\1/p" "$log" | head -1)
  if [ -n "$over" ]; then echo "Too big for the watch by $((over / 1024 + 1)) KB. Remove an alien or use shorter sounds."; else grep -E "^error" -A6 "$log" | head -30; fi
  exit 1
}
elf=app/target/thumbv7em-none-eabi/release/xenoshift
"$(find "$(rustc --print sysroot)" -name llvm-objcopy | head -1)" -O binary --set-section-flags .data=alloc,load,contents "$elf" app/target/xenoshift.bin
v=$(($(cat app/VERSION) + 1)); tmp=app/target/new.wp2app; rm -f "$tmp"
run() { studio/.venv/bin/python -c 'import sys; from wp2apps.cli import main; sys.exit(main())' "$@"; }
run pack app/target/xenoshift.bin --elf "$elf" --name xenoshift --version "$v" --output "$tmp" >/dev/null
size=$(run info "$tmp" | sed -n 's/.*"image_size": \([0-9]*\).*/\1/p')
# the newest build stays in dist, earlier ones move to dist/old
mkdir -p dist/old; find dist -maxdepth 1 -name "omnitrix-*.wp2app" -exec mv {} dist/old/ \;
mv "$tmp" "dist/omnitrix-v$v.wp2app"; echo "$v" > app/VERSION
echo "BUILT v$v size $size"
