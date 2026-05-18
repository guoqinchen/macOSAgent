#!/usr/bin/env bash
# magent Homebrew installation script
# Usage: bash scripts/install.sh
#
# 注意：此脚本从项目根目录运行
# cd /path/to/macOSAgent && bash scripts/install.sh

set -euo pipefail

BREW_TAP="magent/tap"
BREW_FORMULA="magent"

echo "🔍 Checking prerequisites..."

# Check Homebrew
if ! command -v brew &>/dev/null; then
    echo "❌ Homebrew is not installed. Please install it from https://brew.sh"
    exit 1
fi

# Check Rust
if ! command -v rustc &>/dev/null; then
    echo "⚠️  Rust is not installed. Installing via rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi

echo "🛠  Building magent from source..."
cargo build --release

echo "📦 Installing magent to /usr/local/bin..."
sudo cp target/release/magent /usr/local/bin/magent

echo "📁 Creating config directory..."
mkdir -p "$HOME/.magent"

echo "✅ magent v0.2.0 installed successfully!"
echo ""
echo "   Run 'magent init' to configure your API key."
echo "   Run 'magent \"your query\"' to start using magent."
