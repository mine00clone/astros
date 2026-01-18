#!/usr/bin/env bash
# Astros Initial Setup Script
# Usage: ./scripts/setup.sh

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_ROOT"

echo "🚀 Astros Perpetual Setup"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

# Check Rust version
echo "📋 Checking prerequisites..."
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust is not installed"
    echo "   Install from: https://rustup.rs"
    exit 1
fi

RUST_VERSION=$(rustc --version | awk '{print $2}')
echo "✅ Rust version: $RUST_VERSION"

# Check if .env exists
if [ -f ".env" ]; then
    echo "⚠️  .env file already exists"
    read -p "   Overwrite? (y/N): " -n 1 -r
    echo
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        echo "   Skipping .env creation"
    else
        cp .env.example .env
        echo "✅ Created .env from .env.example"
    fi
else
    cp .env.example .env
    echo "✅ Created .env from .env.example"
fi

# Create data directory
mkdir -p data
echo "✅ Created data directory"

# Build all crates
echo ""
echo "🔨 Building all crates..."
cargo build --workspace

echo ""
echo "✅ Setup complete!"
echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "📝 Next steps:"
echo ""
echo "1. Edit .env file:"
echo "   vim .env"
echo ""
echo "2. Add your Sui private key:"
echo "   SUI_PRIVATE_KEY=suiprivkey1..."
echo ""
echo "3. Generate API key:"
echo "   cargo run -p astros-cli -- apikey apply --label my-bot"
echo ""
echo "4. Add API credentials to .env:"
echo "   ASTROS_API_KEY=UK_..."
echo "   ASTROS_API_SECRET=sk_..."
echo ""
echo "5. Verify API key:"
echo "   cargo run -p astros-cli -- apikey verify"
echo ""
echo "6. Read the documentation:"
echo "   - docs/SETUP.md"
echo "   - docs/ARCHITECTURE.md"
echo "   - README.md"
echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
