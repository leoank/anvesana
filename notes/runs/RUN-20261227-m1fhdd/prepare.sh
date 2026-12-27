#!/usr/bin/env bash
# What the Linux baseline needs, once, from the repo root. Safe to stop and start again: downloads
# resume and the build goes on. About 70 GiB of models, and a CUTLASS build that takes half an hour.
set -euo pipefail
fhs() { nix develop -c anvesana-fhs -c "$1"; }
fhs "uv run bench setup --machine bbaum-pc-7"
fhs "uv run --no-sync python scripts/llm-fetch.py llama-cpp"
fhs "uv run --no-sync python scripts/llm-fetch.py models --models gpt-oss-20b,gpt-oss-120b"
# Built here so that the first measured run does not start on a hot machine.
fhs "uv run --no-sync python -c 'import os; from anvesana.suite import cutlass_gemm as c; print(c.build_profiler(c.default_build_root(), c.local_arch(), os.cpu_count() // 2))'"
nix build .#anvesana --no-link
echo "ready: bash $(dirname "$0")/run.sh"
