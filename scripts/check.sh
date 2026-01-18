#!/usr/bin/env bash
# Astros Code Quality Check Script
# Usage: ./scripts/check.sh

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_ROOT"

echo "🔍 Running code quality checks..."
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

# Check formatting
echo "📝 Checking code formatting..."
cargo fmt --all --check
echo "✅ Code formatting OK"
echo ""

# Run clippy
echo "📎 Running clippy (linter)..."
cargo clippy --workspace --all-targets -- -D warnings
echo "✅ Clippy OK"
echo ""

# Run tests
echo "🧪 Running tests..."
cargo test --workspace
echo "✅ Tests OK"
echo ""

# Check for outdated dependencies
echo "📦 Checking for outdated dependencies..."
if command -v cargo-outdated &> /dev/null; then
    cargo outdated
else
    echo "⚠️  cargo-outdated not installed"
    echo "   Install with: cargo install cargo-outdated"
fi
echo ""

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "✅ All checks passed!"
