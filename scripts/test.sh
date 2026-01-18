#!/usr/bin/env bash
# Astros Test Script
# Usage: ./scripts/test.sh [crate-name] [--nocapture]

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_ROOT"

print_usage() {
    echo "Usage: $0 [crate-name] [--nocapture]"
    echo ""
    echo "Examples:"
    echo "  $0                    # Run all tests"
    echo "  $0 --nocapture        # Run all tests with output"
    echo "  $0 astros-sui         # Run tests for specific crate"
    echo "  $0 astros-sui --nocapture  # Run tests with output"
    echo ""
    echo "Available crates:"
    echo "  - astros-types"
    echo "  - astros-error"
    echo "  - astros-signing"
    echo "  - astros-config"
    echo "  - astros-sui"
    echo "  - astros-apikey"
    echo "  - astros-rest"
    echo "  - astros-ws"
    echo "  - astros-state"
    echo "  - astros-store"
    echo "  - astros-engine"
}

CRATE=""
NOCAPTURE_FLAG=""

for arg in "$@"; do
    case $arg in
        --help|-h)
            print_usage
            exit 0
            ;;
        --nocapture)
            NOCAPTURE_FLAG="-- --nocapture"
            ;;
        astros-*)
            CRATE="$arg"
            ;;
        *)
            echo "Unknown argument: $arg"
            print_usage
            exit 1
            ;;
    esac
done

if [ -n "$CRATE" ]; then
    echo "🧪 Running tests for $CRATE"
    cargo test -p "$CRATE" $NOCAPTURE_FLAG
else
    echo "🧪 Running all tests"
    cargo test --workspace $NOCAPTURE_FLAG
fi

echo "✅ All tests passed!"
