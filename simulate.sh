#!/usr/bin/env bash
# Opens Xenoshift in a window. Mouse = touch, scroll wheel or arrow keys = crown, Esc = crown press (or the BACK, PRESS and NEXT buttons beside the screen), A = always-on screen on or off. Close the window to quit.
# A pretend phone (tools/demo-phone.py) sends the maps a made-up drive.
set -euo pipefail
cd "$(dirname "$0")"; root=$PWD
export PATH="$HOME/.cargo/bin:$PATH"
./setup.sh
host=$(rustc -vV | sed -n 's/^host: //p'); lib=$root/sdk/sim/target/release
(cd sdk/sim && cargo build --release -q)
(cd app && RUSTFLAGS="--cfg wp2_sim --check-cfg=cfg(wp2_sim) -L native=$lib -C link-arg=-Wl,-rpath,$lib" WP2_ICON="$root/app/icon.wp2icon" \
  cargo build -q --target "$host" --target-dir target/sim --config profile.dev.overflow-checks=false --config profile.dev.debug-assertions=false)
node studio/store.mjs
[ $# -gt 0 ] || set -- --store app/target/sim-store
export WP2_SIM_ROOT=$root/sdk; child=; phone=
trap '[ -z "$child" ] || kill "$child" 2>/dev/null; [ -z "$phone" ] || kill "$phone" 2>/dev/null; exit 0' TERM INT
# a pretend phone for MAPS in the menu: http://127.0.0.1:4174 takes a start and a destination
port=$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
PYTHONDONTWRITEBYTECODE=1 python3 tools/demo-phone.py "$port" & phone=$!
"app/target/sim/$host/debug/xenoshift" --tcp "$port" "$@" & child=$!; wait "$child" || true
kill "$phone" 2>/dev/null || true
