#!/bin/sh
# cc wrapper for WSL test262 runs.
# The WSL image has no system cc; zig provides a drop-in C compiler.
# Runners copy this file to a temp bin dir as "cc" and prepend it to PATH,
# so cargo/cc crates can build the starail-engine example.
ZIG="${ZIG:-$HOME/zig-extract/zig-x86_64-linux-0.17.1/zig}"
exec "$ZIG" cc "$@"
