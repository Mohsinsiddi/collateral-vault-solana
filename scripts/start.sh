#!/bin/bash

echo "=============================================="
echo "  Collateral Vault - Start"
echo "=============================================="

# Colors
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

# ============================================
# Step 0: Set Solana to Localhost
# ============================================
echo -e "${YELLOW}Step 0: Setting Solana to localhost...${NC}"
solana config set --url localhost &>/dev/null
echo -e "${GREEN}✅ Solana RPC: http://localhost:8899${NC}"

# ============================================
# Step 1: Check Validator
# ============================================
echo -e "${YELLOW}Step 1: Checking Solana validator...${NC}"

if ! curl -s http://localhost:8899 -X POST -H "Content-Type: application/json" \
    -d '{"jsonrpc":"2.0","id":1,"method":"getHealth"}' | grep -q "ok"; then
    echo -e "${RED}❌ Validator not running!${NC}"
    echo "   Run: solana-test-validator"
    exit 1
fi
echo -e "${GREEN}✅ Validator running${NC}"

# ============================================
# Step 2: Create Keys (if not exist)
# ============================================
echo -e "${YELLOW}Step 2: Setting up keys...${NC}"

mkdir -p keys

if [ ! -f "keys/admin.json" ]; then
    solana-keygen new --outfile keys/admin.json --no-bip39-passphrase --force --silent
    echo -e "${GREEN}✅ Created admin keypair${NC}"
fi

if [ ! -f "keys/user1.json" ]; then
    solana-keygen new --outfile keys/user1.json --no-bip39-passphrase --force --silent
    echo -e "${GREEN}✅ Created user1 keypair${NC}"
fi

if [ ! -f "keys/user2.json" ]; then
    solana-keygen new --outfile keys/user2.json --no-bip39-passphrase --force --silent
    echo -e "${GREEN}✅ Created user2 keypair${NC}"
fi

ADMIN=$(solana-keygen pubkey keys/admin.json)
USER1=$(solana-keygen pubkey keys/user1.json)
USER2=$(solana-keygen pubkey keys/user2.json)

echo "   Admin: $ADMIN"
echo "   User1: $USER1"
echo "   User2: $USER2"

# ============================================
# Step 3: Fund All Addresses
# ============================================
echo -e "${YELLOW}Step 3: Funding addresses...${NC}"

# Fund default wallet (for deployment)
solana airdrop 5 &>/dev/null && echo -e "${GREEN}✅ Funded deployer wallet${NC}" || echo "   Deployer already funded"

# Fund admin
solana airdrop 5 $ADMIN &>/dev/null && echo -e "${GREEN}✅ Funded admin${NC}" || echo "   Admin already funded"

# Fund user1
solana airdrop 2 $USER1 &>/dev/null && echo -e "${GREEN}✅ Funded user1${NC}" || echo "   User1 already funded"

# Fund user2
solana airdrop 2 $USER2 &>/dev/null && echo -e "${GREEN}✅ Funded user2${NC}" || echo "   User2 already funded"

# ============================================
# Step 4: Deploy Program (always)
# ============================================
echo -e "${YELLOW}Step 4: Deploying program...${NC}"

if [ ! -f "target/deploy/collateral_vault.so" ]; then
    echo -e "${RED}❌ Program not built! Run: anchor build${NC}"
    exit 1
fi

PROGRAM_ID=$(solana-keygen pubkey target/deploy/collateral_vault-keypair.json)
echo "   Program ID: $PROGRAM_ID"

solana program deploy target/deploy/collateral_vault.so \
    --program-id target/deploy/collateral_vault-keypair.json

if [ $? -eq 0 ]; then
    echo -e "${GREEN}✅ Program deployed${NC}"
else
    echo -e "${RED}❌ Deploy failed${NC}"
    exit 1
fi

# ============================================
# Step 5: Start Docker
# ============================================
echo -e "${YELLOW}Step 5: Starting Docker services...${NC}"

export PROGRAM_ID
docker-compose up -d --build

echo "   Waiting for backend..."
sleep 5

if curl -s http://localhost:8080/api/health | grep -q "ok"; then
    echo -e "${GREEN}✅ Backend healthy${NC}"
else
    echo -e "${YELLOW}⚠️  Backend starting...${NC}"
    sleep 3
fi

# ============================================
# Done!
# ============================================
echo ""
echo "=============================================="
echo -e "${GREEN}✅ All services started!${NC}"
echo "=============================================="
echo ""
echo "  Dashboard:  http://localhost:8080"
echo "  API:        http://localhost:8080/api/health"
echo "  WebSocket:  ws://localhost:8080/ws"
echo ""
echo "  Program: $PROGRAM_ID"
echo "  Admin:   $ADMIN"
echo "  User1:   $USER1"
echo "  User2:   $USER2"
echo ""
echo "  Next: ./scripts/test-api.sh"
echo "=============================================="