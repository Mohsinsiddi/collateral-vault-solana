#!/bin/bash
BASE="http://localhost:8080"

echo "=============================================="
echo "  Collateral Vault API Tests"
echo "=============================================="

# ========== SETUP (Required Order) ==========

echo -e "\n1. Health Check"
curl -s "$BASE/api/health" | jq

echo -e "\n2. Test Endpoints Ready"
curl -s "$BASE/test/health" | jq

echo -e "\n3. Airdrop SOL to ADMIN (required for create-mint)"
curl -s -X POST "$BASE/test/airdrop/admin" | jq
sleep 1

echo -e "\n4. Airdrop SOL to user1"
curl -s -X POST "$BASE/test/airdrop/user1" | jq

echo -e "\n5. Create USDT Mint (admin pays)"
curl -s -X POST "$BASE/test/create-mint" | jq

echo -e "\n6. Initialize Authority (required before vaults)"
curl -s -X POST "$BASE/test/initialize-authority" | jq

echo -e "\n7. Mint Tokens to user1"
curl -s -X POST "$BASE/test/mint-tokens/user1" -H "Content-Type: application/json" -d '{"amount":1000000000000}' | jq

echo -e "\n8. Initialize Vault for user1"
curl -s -X POST "$BASE/test/initialize-vault/user1" | jq

# ========== OPERATIONS ==========

echo -e "\n9. Deposit 100 USDT"
curl -s -X POST "$BASE/test/deposit" -H "Content-Type: application/json" -d '{"amount":100000000,"user":"user1"}' | jq

echo -e "\n10. Get Balance"
curl -s "$BASE/test/balance/user1" | jq

echo -e "\n11. Lock 50 USDT (CPI)"
curl -s -X POST "$BASE/test/lock" -H "Content-Type: application/json" -d '{"amount":50000000,"user":"user1"}' | jq

echo -e "\n12. Balance After Lock"
curl -s "$BASE/test/balance/user1" | jq

echo -e "\n13. Unlock 25 USDT (CPI)"
curl -s -X POST "$BASE/test/unlock" -H "Content-Type: application/json" -d '{"amount":25000000,"user":"user1"}' | jq

echo -e "\n14. Withdraw 25 USDT"
curl -s -X POST "$BASE/test/withdraw" -H "Content-Type: application/json" -d '{"amount":25000000,"user":"user1"}' | jq

echo -e "\n15. Final Balance"
curl -s "$BASE/test/balance/user1" | jq

echo -e "\n16. TVL"
curl -s "$BASE/vault/tvl" | jq

echo -e "\n17. All Vaults"
curl -s "$BASE/api/vaults" | jq

echo -e "\n=============================================="
echo "  All Tests Complete!"
echo "=============================================="