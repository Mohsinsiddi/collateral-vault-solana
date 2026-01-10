#!/bin/bash
set -e

echo "=============================================="
echo "  Collateral Vault - Start"
echo "=============================================="

# Step 1: Check if validator is running
echo ""
echo "Step 1: Checking Solana validator..."
if curl -s http://localhost:8899/health > /dev/null 2>&1; then
    echo "✅ Validator is running"
else
    echo "❌ Validator not running!"
    echo ""
    echo "Please start validator first in another terminal:"
    echo ""
    echo "    solana-test-validator"
    echo ""
    echo "Then run this script again."
    exit 1
fi

# Step 2: Deploy program if not deployed
echo ""
echo "Step 2: Checking program deployment..."
if [ -f "target/deploy/collateral_vault.so" ]; then
    PROGRAM_ID=$(solana-keygen pubkey target/deploy/collateral_vault-keypair.json 2>/dev/null || echo "")
    
    if [ -n "$PROGRAM_ID" ]; then
        echo "Program ID: $PROGRAM_ID"
        
        # Check if already deployed
        if solana program show "$PROGRAM_ID" > /dev/null 2>&1; then
            echo "✅ Program already deployed"
        else
            echo "Deploying program..."
            anchor deploy
            echo "✅ Program deployed"
        fi
        
        export PROGRAM_ID
    fi
else
    echo "⚠️  Program not built. Building..."
    anchor build
    
    PROGRAM_ID=$(solana-keygen pubkey target/deploy/collateral_vault-keypair.json)
    echo "Program ID: $PROGRAM_ID"
    
    echo "Deploying program..."
    anchor deploy
    echo "✅ Program deployed"
    
    export PROGRAM_ID
fi

# Step 3: Start Docker services
echo ""
echo "Step 3: Starting Docker services..."
docker-compose down 2>/dev/null || true
docker-compose up -d --build

# Step 4: Wait for backend
echo ""
echo "Step 4: Waiting for backend..."
for i in {1..30}; do
    if curl -s http://localhost:8080/api/health > /dev/null 2>&1; then
        echo "✅ Backend is ready"
        break
    fi
    echo "  Waiting... ($i/30)"
    sleep 2
done

# Final status
echo ""
echo "=============================================="
echo "  All Services Running!"
echo "=============================================="
echo ""
echo "  Validator: http://localhost:8899"
echo "  Backend:   http://localhost:8080"
echo "  WebSocket: ws://localhost:8080/ws"
echo "  Database:  localhost:5432"
echo ""
echo "  Test with: ./scripts/test-api.sh"
echo "  Stop with: ./scripts/stop.sh"
echo ""
