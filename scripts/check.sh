#!/bin/bash

echo "=============================================="
echo "  Collateral Vault - Pre-flight Check"
echo "=============================================="
echo ""

ERRORS=0
WARNINGS=0

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

check_pass() {
    echo -e "  ${GREEN}✅ $1${NC}"
}

check_fail() {
    echo -e "  ${RED}❌ $1${NC}"
    ERRORS=$((ERRORS + 1))
}

check_warn() {
    echo -e "  ${YELLOW}⚠️  $1${NC}"
    WARNINGS=$((WARNINGS + 1))
}

version_gte() {
    [ "$(printf '%s\n' "$2" "$1" | sort -V | head -n1)" = "$2" ]
}

# ============================================
# 1. Docker
# ============================================
echo "1. Checking Docker..."

if command -v docker &> /dev/null; then
    DOCKER_VERSION=$(docker --version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1)
    if version_gte "$DOCKER_VERSION" "20.0.0"; then
        check_pass "Docker $DOCKER_VERSION (>= 20.0.0)"
    else
        check_fail "Docker $DOCKER_VERSION (requires >= 20.0.0)"
    fi
    
    # Check if Docker daemon is running
    if docker info &> /dev/null; then
        check_pass "Docker daemon is running"
    else
        check_fail "Docker daemon is NOT running - start Docker Desktop"
    fi
else
    check_fail "Docker not installed"
    echo ""
    echo "    Install Docker:"
    echo "      macOS: brew install --cask docker"
    echo "      Ubuntu: sudo apt-get install -y docker.io"
fi

# ============================================
# 2. Docker Compose
# ============================================
echo ""
echo "2. Checking Docker Compose..."

if command -v docker-compose &> /dev/null; then
    COMPOSE_VERSION=$(docker-compose --version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1)
    check_pass "Docker Compose $COMPOSE_VERSION"
elif docker compose version &> /dev/null; then
    COMPOSE_VERSION=$(docker compose version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1)
    check_pass "Docker Compose (plugin) $COMPOSE_VERSION"
else
    check_fail "Docker Compose not installed"
fi

# ============================================
# 3. Docker Container Conflicts
# ============================================
echo ""
echo "3. Checking for Container Conflicts..."

POSTGRES_CONFLICT=$(docker ps -a --filter "name=vault-postgres" --format "{{.ID}}" 2>/dev/null)
BACKEND_CONFLICT=$(docker ps -a --filter "name=vault-backend" --format "{{.ID}}" 2>/dev/null)

if [ -n "$POSTGRES_CONFLICT" ]; then
    check_warn "Existing vault-postgres container found (ID: ${POSTGRES_CONFLICT:0:12})"
    echo "         Run: docker rm -f vault-postgres"
elif [ -n "$BACKEND_CONFLICT" ]; then
    check_warn "Existing vault-backend container found (ID: ${BACKEND_CONFLICT:0:12})"
    echo "         Run: docker rm -f vault-backend"
else
    check_pass "No conflicting containers"
fi

# Check for port conflicts
if lsof -i :5432 &> /dev/null; then
    PORT_5432_PROC=$(lsof -i :5432 | grep LISTEN | head -1 | awk '{print $1}')
    if [ "$PORT_5432_PROC" != "com.docke" ] && [ "$PORT_5432_PROC" != "docker" ]; then
        check_warn "Port 5432 in use by $PORT_5432_PROC (needed for PostgreSQL)"
        echo "         Run: lsof -i :5432 to see details"
    else
        check_pass "Port 5432 available (Docker)"
    fi
else
    check_pass "Port 5432 available"
fi

if lsof -i :8080 &> /dev/null; then
    PORT_8080_PROC=$(lsof -i :8080 | grep LISTEN | head -1 | awk '{print $1}')
    if [ "$PORT_8080_PROC" != "com.docke" ] && [ "$PORT_8080_PROC" != "docker" ]; then
        check_warn "Port 8080 in use by $PORT_8080_PROC (needed for Backend)"
        echo "         Run: lsof -i :8080 to see details"
    else
        check_pass "Port 8080 available (Docker)"
    fi
else
    check_pass "Port 8080 available"
fi

if lsof -i :8899 &> /dev/null; then
    check_warn "Port 8899 in use (needed for Solana validator)"
    echo "         Stop existing validator or run: lsof -i :8899"
else
    check_pass "Port 8899 available"
fi

# ============================================
# 4. Solana CLI
# ============================================
echo ""
echo "4. Checking Solana CLI..."

if command -v solana &> /dev/null; then
    SOLANA_VERSION=$(solana --version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1)
    if version_gte "$SOLANA_VERSION" "1.18.0"; then
        check_pass "Solana CLI $SOLANA_VERSION (>= 1.18.0)"
    else
        check_warn "Solana CLI $SOLANA_VERSION (recommend >= 1.18.0)"
    fi
else
    check_fail "Solana CLI not installed"
    echo ""
    echo "    Install with:"
    echo "      curl --proto '=https' --tlsv1.2 -sSfL https://solana-install.solana.workers.dev | bash"
fi

# ============================================
# 5. Anchor CLI
# ============================================
echo ""
echo "5. Checking Anchor CLI..."

if command -v anchor &> /dev/null; then
    ANCHOR_VERSION=$(anchor --version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1)
    if version_gte "$ANCHOR_VERSION" "0.29.0"; then
        check_pass "Anchor CLI $ANCHOR_VERSION (>= 0.29.0)"
    else
        check_warn "Anchor CLI $ANCHOR_VERSION (recommend >= 0.29.0)"
    fi
else
    check_fail "Anchor CLI not installed"
    echo ""
    echo "    Install with:"
    echo "      curl --proto '=https' --tlsv1.2 -sSfL https://solana-install.solana.workers.dev | bash"
fi

# ============================================
# 6. Rust/Cargo
# ============================================
echo ""
echo "6. Checking Rust/Cargo..."

if command -v rustc &> /dev/null; then
    RUST_VERSION=$(rustc --version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1)
    if version_gte "$RUST_VERSION" "1.70.0"; then
        check_pass "Rust $RUST_VERSION (>= 1.70.0)"
    else
        check_warn "Rust $RUST_VERSION (recommend >= 1.70.0)"
    fi
else
    check_fail "Rust not installed"
    echo ""
    echo "    Install with:"
    echo "      curl --proto '=https' --tlsv1.2 -sSfL https://solana-install.solana.workers.dev | bash"
fi

if command -v cargo &> /dev/null; then
    CARGO_VERSION=$(cargo --version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1)
    check_pass "Cargo $CARGO_VERSION"
else
    check_fail "Cargo not installed"
fi

# ============================================
# 7. Node.js
# ============================================
echo ""
echo "7. Checking Node.js..."

if command -v node &> /dev/null; then
    NODE_VERSION=$(node --version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1)
    if version_gte "$NODE_VERSION" "18.0.0"; then
        check_pass "Node.js $NODE_VERSION (>= 18.0.0)"
    else
        check_warn "Node.js $NODE_VERSION (recommend >= 18.0.0)"
    fi
else
    check_warn "Node.js not installed (optional, needed for anchor test)"
fi

# ============================================
# 8. jq (JSON parser)
# ============================================
echo ""
echo "8. Checking jq..."

if command -v jq &> /dev/null; then
    JQ_VERSION=$(jq --version | grep -oE '[0-9]+\.[0-9]+' | head -1)
    check_pass "jq $JQ_VERSION"
else
    check_fail "jq not installed (required for test scripts)"
    echo ""
    echo "    Install with:"
    echo "      macOS: brew install jq"
    echo "      Ubuntu: sudo apt-get install -y jq"
fi

# ============================================
# 9. Solana Config
# ============================================
echo ""
echo "9. Checking Solana Configuration..."

if command -v solana &> /dev/null; then
    SOLANA_URL=$(solana config get | grep "RPC URL" | awk '{print $3}')
    if [[ "$SOLANA_URL" == *"localhost"* ]] || [[ "$SOLANA_URL" == *"127.0.0.1"* ]]; then
        check_pass "Solana RPC: $SOLANA_URL"
    else
        check_warn "Solana RPC: $SOLANA_URL (should be localhost)"
        echo "         Run: solana config set --url localhost"
    fi
    
    KEYPAIR_PATH=$(solana config get | grep "Keypair Path" | awk '{print $3}')
    if [ -f "$KEYPAIR_PATH" ]; then
        check_pass "Keypair exists: $KEYPAIR_PATH"
        WALLET_ADDRESS=$(solana address 2>/dev/null)
        echo "         Address: $WALLET_ADDRESS"
    else
        check_fail "Keypair not found: $KEYPAIR_PATH"
        echo "         Run: solana-keygen new"
    fi
fi

# ============================================
# 10. Anchor Build Check
# ============================================
echo ""
echo "10. Checking Anchor Build..."

if [ -f "target/deploy/collateral_vault.so" ]; then
    SO_SIZE=$(ls -lh target/deploy/collateral_vault.so | awk '{print $5}')
    check_pass "Program built: target/deploy/collateral_vault.so ($SO_SIZE)"
    
    if [ -f "target/deploy/collateral_vault-keypair.json" ]; then
        PROGRAM_ID=$(solana-keygen pubkey target/deploy/collateral_vault-keypair.json 2>/dev/null)
        check_pass "Program ID: $PROGRAM_ID"
    else
        check_warn "Program keypair not found"
    fi
else
    check_fail "Program NOT built"
    echo ""
    echo "    Run: anchor build"
fi

# ============================================
# 11. Anchor.toml Sync Check
# ============================================
echo ""
echo "11. Checking Anchor.toml Program ID Sync..."

if [ -f "Anchor.toml" ] && [ -f "target/deploy/collateral_vault-keypair.json" ]; then
    KEYPAIR_PROGRAM_ID=$(solana-keygen pubkey target/deploy/collateral_vault-keypair.json 2>/dev/null)
    TOML_PROGRAM_ID=$(grep -A1 '\[programs.localnet\]' Anchor.toml | grep 'collateral_vault' | grep -oE '[A-Za-z0-9]{32,44}')
    
    if [ "$KEYPAIR_PROGRAM_ID" == "$TOML_PROGRAM_ID" ]; then
        check_pass "Program IDs match in Anchor.toml"
    else
        check_fail "Program ID MISMATCH!"
        echo "         Keypair:     $KEYPAIR_PROGRAM_ID"
        echo "         Anchor.toml: $TOML_PROGRAM_ID"
        echo ""
        echo "    Run: anchor keys sync"
    fi
elif [ -f "Anchor.toml" ]; then
    check_warn "Cannot verify - program not built yet"
fi

# ============================================
# 12. lib.rs declare_id Check
# ============================================
echo ""
echo "12. Checking lib.rs declare_id..."

if [ -f "programs/collateral-vault/src/lib.rs" ] && [ -f "target/deploy/collateral_vault-keypair.json" ]; then
    KEYPAIR_PROGRAM_ID=$(solana-keygen pubkey target/deploy/collateral_vault-keypair.json 2>/dev/null)
    LIB_PROGRAM_ID=$(grep 'declare_id!' programs/collateral-vault/src/lib.rs | grep -oE '[A-Za-z0-9]{32,44}')
    
    if [ "$KEYPAIR_PROGRAM_ID" == "$LIB_PROGRAM_ID" ]; then
        check_pass "Program ID matches in lib.rs"
    else
        check_fail "Program ID MISMATCH in lib.rs!"
        echo "         Keypair: $KEYPAIR_PROGRAM_ID"
        echo "         lib.rs:  $LIB_PROGRAM_ID"
        echo ""
        echo "    Run: anchor keys sync"
    fi
elif [ -f "programs/collateral-vault/src/lib.rs" ]; then
    check_warn "Cannot verify - program not built yet"
fi

# ============================================
# 13. WebSocket Tools (Optional)
# ============================================
echo ""
echo "13. Checking WebSocket Tools (optional)..."

if command -v websocat &> /dev/null; then
    WEBSOCAT_VERSION=$(websocat --version 2>/dev/null | head -1)
    check_pass "websocat installed ($WEBSOCAT_VERSION)"
elif command -v wscat &> /dev/null; then
    check_pass "wscat installed"
else
    check_warn "No WebSocket client (websocat/wscat) - install for WS testing"
    echo "         macOS: brew install websocat"
    echo "         Ubuntu: sudo apt-get install websocat"
fi

# ============================================
# 14. Docker Files Check
# ============================================
echo ""
echo "14. Checking Docker Files..."

if [ -f "Dockerfile.backend" ]; then
    check_pass "Dockerfile.backend exists"
else
    check_fail "Dockerfile.backend missing"
fi

if [ -f "docker-compose.yml" ]; then
    check_pass "docker-compose.yml exists"
else
    check_fail "docker-compose.yml missing"
fi

if [ -d "migrations" ]; then
    MIGRATION_COUNT=$(ls -1 migrations/*.sql 2>/dev/null | wc -l)
    check_pass "migrations/ exists ($MIGRATION_COUNT SQL files)"
else
    check_fail "migrations/ directory missing"
fi

# ============================================
# 15. Scripts Check
# ============================================
echo ""
echo "15. Checking Scripts..."

for script in scripts/check.sh scripts/start.sh scripts/stop.sh scripts/test-api.sh scripts/clean.sh; do
    if [ -f "$script" ]; then
        if [ -x "$script" ]; then
            check_pass "$script (executable)"
        else
            check_warn "$script (not executable - run: chmod +x $script)"
        fi
    else
        if [ "$script" == "scripts/clean.sh" ]; then
            check_warn "$script missing (optional)"
        else
            check_fail "$script missing"
        fi
    fi
done

# ============================================
# Summary
# ============================================
echo ""
echo "=============================================="
echo "  Summary"
echo "=============================================="
echo ""

if [ $ERRORS -eq 0 ] && [ $WARNINGS -eq 0 ]; then
    echo -e "  ${GREEN}✅ All checks passed! Ready for demo.${NC}"
    echo ""
    echo "  Next steps:"
    echo "    Terminal 1: solana-test-validator"
    echo "    Terminal 2: ./scripts/start.sh"
    echo "    Terminal 2: ./scripts/test-api.sh"
    echo "    Browser:    http://localhost:8080"
elif [ $ERRORS -eq 0 ]; then
    echo -e "  ${YELLOW}⚠️  $WARNINGS warning(s) - should still work${NC}"
    echo ""
    echo "  Next steps:"
    echo "    Terminal 1: solana-test-validator"
    echo "    Terminal 2: ./scripts/start.sh"
    echo "    Terminal 2: ./scripts/test-api.sh"
    echo "    Browser:    http://localhost:8080"
else
    echo -e "  ${RED}❌ $ERRORS error(s), $WARNINGS warning(s)${NC}"
    echo ""
    echo "  Fix the errors above before running demo."
    echo ""
    echo "  Quick install all tools:"
    echo "    curl --proto '=https' --tlsv1.2 -sSfL https://solana-install.solana.workers.dev | bash"
fi

echo ""
echo "=============================================="

exit $ERRORS