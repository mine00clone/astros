#!/usr/bin/env bash
# Astros API Key Management Script
# Usage: ./scripts/apikey.sh [apply|list|remove|verify]

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_ROOT"

print_usage() {
    echo "Usage: $0 [command] [options]"
    echo ""
    echo "Commands:"
    echo "  apply   - Create a new API key"
    echo "  list    - List all API keys"
    echo "  remove  - Remove an API key"
    echo "  verify  - Verify an API key"
    echo ""
    echo "Examples:"
    echo "  $0 apply my-trading-bot"
    echo "  $0 list"
    echo "  $0 remove UK_..."
    echo "  $0 verify"
    echo ""
    echo "Environment variables:"
    echo "  SUI_PRIVATE_KEY    - Your Sui wallet private key"
    echo "  ASTROS_API_KEY     - Your Astros API key"
    echo "  ASTROS_API_SECRET  - Your Astros API secret"
}

if [ $# -lt 1 ]; then
    print_usage
    exit 1
fi

COMMAND=$1
shift

case $COMMAND in
    apply)
        if [ $# -lt 1 ]; then
            echo "Error: Missing label argument"
            echo "Usage: $0 apply <label> [--dry-run]"
            exit 1
        fi

        LABEL=$1
        shift

        DRY_RUN=""
        if [ "$1" == "--dry-run" ]; then
            DRY_RUN="--dry-run"
        fi

        echo "📝 Applying for API key with label: $LABEL"
        cargo run -p astros-cli -- apikey apply --label "$LABEL" $DRY_RUN
        ;;

    list)
        echo "📋 Fetching API key list..."
        cargo run -p astros-cli -- apikey list
        ;;

    remove)
        if [ $# -lt 1 ]; then
            echo "Error: Missing API key argument"
            echo "Usage: $0 remove <api-key>"
            exit 1
        fi

        API_KEY=$1
        echo "🗑️  Removing API key: $API_KEY"
        cargo run -p astros-cli -- apikey remove --api-key "$API_KEY"
        ;;

    verify)
        echo "🔍 Verifying API key..."
        cargo run -p astros-cli -- apikey verify
        ;;

    --help|-h)
        print_usage
        exit 0
        ;;

    *)
        echo "Unknown command: $COMMAND"
        print_usage
        exit 1
        ;;
esac
