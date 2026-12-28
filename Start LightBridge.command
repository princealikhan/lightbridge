#!/bin/sh
# Double-click me: starts LightBridge and opens the setup page.
cd "$(dirname "$0")" || exit 1
if [ ! -x daemon/target/release/lightbridge ]; then
  echo "LightBridge is not built yet. Install Rust from https://rustup.rs, then run:"
  echo "  cd daemon && cargo build --release"
  exit 1
fi
exec daemon/target/release/lightbridge open
