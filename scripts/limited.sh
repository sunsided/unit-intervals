#!/usr/bin/env bash
# Runs a command with a CPU cap and a total memory cap.
#
# Environment:
#   LIMIT_CPUS  number of CPUs the command may use (default: 2)
#   LIMIT_MEM   memory for the command and all its children, with K/M/G suffix (default: 4G)
#
# With a systemd user session, the command runs in a transient scope. The kernel then
# limits the whole process tree: the CPU quota throttles it, and the memory limit kills it
# (no swap) instead of the machine. Without systemd, the script falls back to `nice` plus a
# per-process address-space limit. That limit applies to each process, not to the tree.
set -euo pipefail

if [ "$#" -eq 0 ]; then
    echo "usage: LIMIT_CPUS=2 LIMIT_MEM=4G $0 <command> [args...]" >&2
    exit 2
fi

cpus="${LIMIT_CPUS:-2}"
mem="${LIMIT_MEM:-4G}"

# Cargo, cargo-mutants and Kani read these to size their own parallelism.
export CARGO_BUILD_JOBS="$cpus"
export RUST_TEST_THREADS="$cpus"

if command -v systemd-run >/dev/null 2>&1 && systemd-run --user --scope --quiet true 2>/dev/null; then
    exec systemd-run --user --scope --quiet \
        -p "CPUQuota=$((cpus * 100))%" \
        -p "MemoryMax=$mem" \
        -p MemorySwapMax=0 \
        -- "$@"
fi

case "$mem" in
    *K) mem_kib="${mem%K}" ;;
    *M) mem_kib="$(( ${mem%M} * 1024 ))" ;;
    *G) mem_kib="$(( ${mem%G} * 1024 * 1024 ))" ;;
    *) mem_kib="$(( mem / 1024 ))" ;;
esac

echo "limited.sh: no systemd user session; using nice and a per-process limit of $mem" >&2
ulimit -v "$mem_kib"
exec nice -n 10 "$@"
