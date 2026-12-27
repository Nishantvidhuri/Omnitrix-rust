#!/usr/bin/env bash
# Starts Xenoshift Studio and opens it in the browser. Ctrl+C stops it.
cd "$(dirname "$0")"; (sleep 1; open http://localhost:4173) & exec node studio/server.mjs
