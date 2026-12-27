#!/usr/bin/env bash
# Prepares a fresh copy: the Python tools, the watch's compiler target and the sample pictures. Runs by itself when needed; never replaces your own pictures.
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
for t in cargo node python3; do command -v "$t" >/dev/null || { echo "Please install $t first (see README.md)."; exit 1; }; done
for f in sprites.rs clips.rs; do [ -f "app/src/$f" ] || cp "app/samples/$f" "app/src/$f"; done
[ -x studio/.venv/bin/python ] || { python3 -m venv studio/.venv; studio/.venv/bin/pip -q install pillow "bleak>=3.1.0" pycryptodome yt-dlp yt-dlp-ejs; }
[ -f app/icon.wp2icon ] || { cp app/samples/icon.png app/icon.png; PYTHONPATH="$PWD/sdk/src" studio/.venv/bin/python -m wp2apps.icon app/icon.png app/icon.wp2icon; }
if command -v rustup >/dev/null; then rustup target add thumbv7em-none-eabi >/dev/null 2>&1; rustup component add llvm-tools >/dev/null 2>&1; fi
