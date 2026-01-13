#!/bin/bash

echo "=============================================="
echo "  Collateral Vault - Clean"
echo "=============================================="
echo ""

# Colors
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

# ============================================
# 1. Stop Docker
# ============================================
echo -e "${YELLOW}[1/5] Stopping Docker...${NC}"
docker-compose down -v --remove-orphans 2>/dev/null
docker rm -f vault-postgres vault-backend 2>/dev/null
echo -e "${GREEN}   ✅ Containers stopped${NC}"

# ============================================
# 2. Remove Database
# ============================================
echo -e "${YELLOW}[2/5] Removing database...${NC}"
docker volume rm collateral-vault_postgres-data 2>/dev/null
docker volume rm collateral-vault-solana_postgres-data 2>/dev/null
echo -e "${GREEN}   ✅ Database cleaned${NC}"

# ============================================
# 3. Remove Networks
# ============================================
echo -e "${YELLOW}[3/5] Removing networks...${NC}"
docker network rm collateral-vault_vault-network 2>/dev/null
docker network rm collateral-vault-solana_vault-network 2>/dev/null
echo -e "${GREEN}   ✅ Networks removed${NC}"

# ============================================
# 4. Remove Validator Ledger
# ============================================
echo -e "${YELLOW}[4/5] Removing validator ledger...${NC}"
rm -rf test-ledger
echo -e "${GREEN}   ✅ Validator ledger cleaned${NC}"

# ============================================
# 5. Ask About Keys
# ============================================
echo ""
echo -e "${YELLOW}[5/5] Keys:${NC}"
if [ -d "keys" ] && [ "$(ls -A keys 2>/dev/null)" ]; then
    echo "   Found keys:"
    ls keys/*.json 2>/dev/null | while read f; do
        echo "     - $(basename $f): $(solana-keygen pubkey $f 2>/dev/null | head -c 20)..."
    done
    echo ""
    read -p "   Delete keys? (y/N): " DELETE_KEYS
    if [[ "$DELETE_KEYS" == "y" ]]; then
        rm -rf keys/*.json 2>/dev/null
        echo -e "${GREEN}   ✅ Keys deleted${NC}"
    else
        echo -e "${GREEN}   ✅ Keys kept${NC}"
    fi
else
    echo -e "${GREEN}   ✅ No keys to delete${NC}"
fi

# ============================================
# Done
# ============================================
echo ""
echo -e "${GREEN}=============================================="
echo "  ✅ Clean complete!"
echo "==============================================${NC}"
echo ""
echo "  Next steps:"
echo ""
echo "    Terminal 1: solana-test-validator"
echo "    Terminal 2: ./scripts/start.sh"
echo "               ./scripts/test-api.sh"
echo ""
echo "    Browser:    http://localhost:8080"
echo ""