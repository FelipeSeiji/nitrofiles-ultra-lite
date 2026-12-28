#!/bin/sh
set -eu
cd "$(dirname "$0")"
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=~"
cargo build --release --locked
install -m755 "${CARGO_TARGET_DIR:-target}/release/nitrofiles" ./nitrofiles
