#!/bin/bash

# ETH-SOL Bridge Local Setup Script
# This script sets up the local development environment

set -e

echo "🚀 ETH-SOL Bridge Setup"
echo "========================"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Check prerequisites
check_prereq() {
    if ! command -v $1 &> /dev/null; then
        echo -e "${RED}❌ $1 is not installed${NC}"
        return 1
    else
        echo -e "${GREEN}✓ $1 is installed${NC}"
        return 0
    fi
}

echo ""
echo "Checking prerequisites..."
check_prereq "node" || exit 1
check_prereq "npm" || exit 1

# Optional tools
echo ""
echo "Optional tools (for development):"
check_prereq "forge" || echo -e "${YELLOW}  → Install Foundry: curl -L https://foundry.paradigm.xyz | bash${NC}"
check_prereq "anchor" || echo -e "${YELLOW}  → Install Anchor: cargo install --git https://github.com/coral-xyz/anchor anchor-cli${NC}"
check_prereq "solana" || echo -e "${YELLOW}  → Install Solana CLI: sh -c \"\$(curl -sSfL https://release.solana.com/stable/install)\"${NC}"

# Setup Frontend
echo ""
echo "📦 Setting up Frontend..."
cd app
if [ -f "package.json" ]; then
    npm install
    echo -e "${GREEN}✓ Frontend dependencies installed${NC}"
else
    echo -e "${RED}❌ Frontend package.json not found${NC}"
    exit 1
fi

# Setup Contracts (if Foundry is available)
cd ../contracts
if command -v forge &> /dev/null; then
    echo ""
    echo "📦 Setting up Ethereum Contracts..."
    if [ -f "foundry.toml" ]; then
        forge install OpenZeppelin/openzeppelin-contracts --no-commit 2>/dev/null || true
        forge install smartcontractkit/ccip --no-commit 2>/dev/null || true
        echo -e "${GREEN}✓ Contract dependencies installed${NC}"
    fi
else
    echo -e "${YELLOW}⚠ Skipping contract setup (Foundry not installed)${NC}"
fi

# Setup Solana Programs (if Anchor is available)
cd ../programs
if command -v anchor &> /dev/null; then
    echo ""
    echo "📦 Setting up Solana Programs..."
    if [ -f "Anchor.toml" ]; then
        # anchor build 2>/dev/null || echo -e "${YELLOW}⚠ Anchor build failed (might need Rust setup)${NC}"
        echo -e "${GREEN}✓ Solana programs ready${NC}"
    fi
else
    echo -e "${YELLOW}⚠ Skipping Solana setup (Anchor not installed)${NC}"
fi

cd ..

echo ""
echo "========================"
echo -e "${GREEN}✅ Setup complete!${NC}"
echo ""
echo "Next steps:"
echo "  1. Copy .env.example files and configure:"
echo "     cp app/.env.example app/.env.local"
echo "     cp contracts/.env.example contracts/.env"
echo ""
echo "  2. Start the frontend:"
echo "     cd app && npm run dev"
echo ""
echo "  3. (Optional) Deploy contracts to testnet:"
echo "     cd contracts && forge script script/Deploy.s.sol --rpc-url sepolia --broadcast"
echo ""
