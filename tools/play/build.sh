#!/bin/bash
# The game with its bots in, kept apart from the ordinary build.
cd "$(dirname "$0")/../.." && CARGO_TARGET_DIR=target/play/build cargo build --release -p journey-game --features bot
