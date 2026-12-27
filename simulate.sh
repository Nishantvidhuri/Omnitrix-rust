#!/usr/bin/env bash
# Opens Xenoshift in a window. Mouse = touch, scroll wheel or arrow keys = crown, Esc = crown press (or the UP, PRESS and DOWN buttons beside the screen), A = always-on screen on or off. Close the window to quit.
set -euo pipefail
cd "$(dirname "$0")"; root=$PWD
export PATH="$HOME/.cargo/bin:$PATH"
./setup.sh
host=$(rustc -vV | sed -n 's/^host: //p'); lib=$root/sdk/sim/target/release
(cd sdk/sim && cargo build --release -q)
(cd app && RUSTFLAGS="--cfg wp2_sim --check-cfg=cfg(wp2_sim) -L native=$lib -C link-arg=-Wl,-rpath,$lib" \
  cargo build -q --target "$host" --target-dir target/sim --config profile.dev.overflow-checks=false --config profile.dev.debug-assertions=false)
export WP2_SIM_ROOT=$root/sdk
exec "app/target/sim/$host/debug/xenoshift" "$@"
