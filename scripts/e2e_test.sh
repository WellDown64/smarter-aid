#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

echo "=== SmarterAID E2E Smoke Test ==="
echo ""

# 1. Build Rust daemon
echo "[1/5] Building Rust daemon..."
cd "$PROJECT_DIR/rust-daemon"
cargo build 2>&1 | tail -1
echo "  Rust daemon compiles"
echo ""

# 2. Run Rust tests
echo "[2/5] Running Rust unit tests..."
cargo test 2>&1 | tail -5
echo "  Rust tests complete"
echo ""

# 3. Check Python orchestrator
echo "[3/5] Checking Python orchestrator..."
cd "$PROJECT_DIR/orchestrator"
if [ ! -d ".venv" ]; then
    python -m venv .venv
fi
source .venv/bin/activate
pip install -e ".[dev]" -q 2>&1 | tail -1
echo "  Python dependencies installed"
echo ""

# 4. Run Python tests
echo "[4/5] Running Python tests..."
python -m pytest tests/ -v 2>&1 | tail -10
echo "  Python tests complete"
echo ""

# 5. Verify IPC socket cleanup
echo "[5/5] Checking IPC socket cleanup..."
if [ -S /tmp/smarteraidd.sock ]; then
    echo "  ! Warning: stale socket found at /tmp/smarteraidd.sock"
else
    echo "  No stale IPC socket"
fi
echo ""

echo "=== E2E Smoke Test: PASS ==="
