#!/usr/bin/env bash

# Build script for astralia-open
# Use:
# <empty>: build the release binary
# setup: install dependencies
# test: run the unit tests
# install: build and deploy system-wide
# restart: kill the running astralia-open, wait 1s, start it; extra arguments are passed to it
# run: install and restart
# uninstall: remove the system-wide install
# ASTRALIA_OPEN_BUILD_JOBS=N: parallel compile jobs (default: all cores)

set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"

BIN=astralia-open
JOBS="${ASTRALIA_OPEN_BUILD_JOBS:-$(nproc)}"
CONF=/etc/astralia-open/default.toml

cmd_default() { cargo build --release -j "$JOBS"; }
cmd_setup() { sudo pacman -Syu --needed rust; }
cmd_test() { cargo test --release -j "$JOBS"; }
cmd_install() {
    cmd_default
    sudo install -Dm755 "target/release/$BIN" "/usr/bin/$BIN"
    sudo install -Dm644 default.toml "$CONF"
}

cmd_restart() { pkill -x "$BIN" || true; sleep 1; "$BIN" "$@"; }
cmd_run() { cmd_install; cmd_restart "$@"; }
cmd_uninstall() { sudo rm -f "/usr/bin/$BIN" "$CONF"; }

main() {
    local cmd="${1:-default}"
    case "$cmd" in
    default | setup | test | install | restart | run | uninstall) shift || true; "cmd_$cmd" "$@" ;;
    *) echo "unknown command: $cmd" >&2; exit 2 ;;
    esac
}

main "$@"
