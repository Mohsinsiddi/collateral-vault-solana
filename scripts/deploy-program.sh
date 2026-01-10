#!/bin/bash
set -e

if ! solana cluster-version > /dev/null 2>&1; then
    echo "Error: Solana validator not running!"
    exit 1
fi

echo "Building program..."
anchor build

echo "Deploying program..."
PROGRAM_ID=$(anchor deploy 2>&1 | grep "Program Id:" | awk '{print $3}')

if [ -z "$PROGRAM_ID" ]; then
    PROGRAM_ID=$(solana program deploy target/deploy/collateral_vault.so --output json | jq -r '.programId')
fi

if [ -n "$PROGRAM_ID" ]; then
    echo "Program deployed: $PROGRAM_ID"
    sed -i.bak "s/PROGRAM_ID=.*/PROGRAM_ID=$PROGRAM_ID/" backend/.env
    echo "Updated backend/.env"
else
    echo "Error: Failed to deploy"
    exit 1
fi
