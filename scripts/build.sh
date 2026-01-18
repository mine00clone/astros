#!/usr/bin/env bash
# Astros Build Script
# Usage: ./scripts/build.sh [crate-name] [--release]

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_ROOT"

print_usage() {
    echo "Usage: $0 [crate-name] [--release]"
    echo ""
    echo "Examples:"
    echo "  $0                    # Build all crates (debug)"
    echo "  $0 --release          # Build all crates (release)"
    echo "  $0 astros-cli         # Build specific crate (debug)"
    echo "  $0 astros-cli --release  # Build specific crate (release)"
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
    echo "  - astros-cli"
}

CRATE=""
RELEASE_FLAG=""

for arg in "$@"; do
    case $arg in
        --help|-h)
            print_usage
            exit 0
            ;;
        --release)
            RELEASE_FLAG="--release"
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
    echo "🔨 Building $CRATE $RELEASE_FLAG"
    cargo build -p "$CRATE" $RELEASE_FLAG
else
    echo "🔨 Building all crates $RELEASE_FLAG"
    cargo build --workspace $RELEASE_FLAG
fi

echo "✅ Build complete!"
