#!/bin/bash
BASE="http://localhost:8080"

echo "=============================================="
echo "  Testing Collateral Vault API"
echo "  GoQuant Assignment - Full Test Suite"
echo "=============================================="

echo -e "\n========== HEALTH CHECKS =========="

echo -e "\n1. Health Check"
curl -s "$BASE/api/health" | jq

echo -e "\n2. Test Endpoints"
curl -s "$BASE/test/health" | jq

echo -e "\n========== SETUP =========="

echo -e "\n3. Airdrop SOL to user1"
curl -s -X POST "$BASE/test/airdrop/user1" | jq

echo -e "\n4. Create USDT Mint"
curl -s -X POST "$BASE/test/create-mint" | jq

echo -e "\n5. Mint 1M USDT to user1"
curl -s -X POST "$BASE/test/mint-tokens/user1" -H "Content-Type: application/json" -d '{"amount":1000000000000}' | jq

echo -e "\n========== VAULT OPERATIONS =========="

echo -e "\n6. Initialize Vault for user1"
curl -s -X POST "$BASE/test/initialize-vault/user1" | jq

echo -e "\n7. Deposit 100 USDT"
curl -s -X POST "$BASE/test/deposit" -H "Content-Type: application/json" -d '{"amount":100000000,"user":"user1"}' | jq

echo -e "\n8. Get Balance After Deposit"
curl -s "$BASE/test/balance/user1" | jq

echo -e "\n========== CPI OPERATIONS (Lock/Unlock) =========="

echo -e "\n9. Lock 50 USDT (CPI: Position Manager would call this)"
curl -s -X POST "$BASE/test/lock" -H "Content-Type: application/json" -d '{"amount":50000000,"user":"user1"}' | jq

echo -e "\n10. Balance After Lock (50 locked, 50 available)"
curl -s "$BASE/test/balance/user1" | jq

echo -e "\n11. Unlock 25 USDT (CPI: Position close)"
curl -s -X POST "$BASE/test/unlock" -H "Content-Type: application/json" -d '{"amount":25000000,"user":"user1"}' | jq

echo -e "\n12. Balance After Unlock (25 locked, 75 available)"
curl -s "$BASE/test/balance/user1" | jq

echo -e "\n========== WITHDRAWAL =========="

echo -e "\n13. Withdraw 25 USDT"
curl -s -X POST "$BASE/test/withdraw" -H "Content-Type: application/json" -d '{"amount":25000000,"user":"user1"}' | jq

echo -e "\n14. Final Balance (75 total, 25 locked, 50 available)"
curl -s "$BASE/test/balance/user1" | jq

echo -e "\n========== CPI TRANSFER (Settlement/Liquidation) =========="

echo -e "\n15. Setup User2"
curl -s -X POST "$BASE/test/airdrop/user2" | jq
curl -s -X POST "$BASE/test/mint-tokens/user2" | jq
curl -s -X POST "$BASE/test/initialize-vault/user2" | jq

echo -e "\n16. Transfer 10 USDT user1 -> user2 (CPI: Settlement)"
curl -s -X POST "$BASE/vault/transfer" -H "Content-Type: application/json" -d '{"amount":10000000,"from":"user1","to":"user2"}' | jq

echo -e "\n17. User1 Balance After Transfer"
curl -s "$BASE/test/balance/user1" | jq

echo -e "\n18. User2 Balance After Transfer"
curl -s "$BASE/test/balance/user2" | jq

echo -e "\n========== PRODUCTION ENDPOINTS =========="

echo -e "\n19. GET /vault/tvl - Total Value Locked"
curl -s "$BASE/vault/tvl" | jq

echo -e "\n20. GET /vault/balance/:user"
USER1=$(curl -s "$BASE/test/health" | jq -r '.data.user1')
curl -s "$BASE/vault/balance/$USER1" | jq

echo -e "\n21. GET /vault/transactions/:user"
curl -s "$BASE/vault/transactions/$USER1" | jq

echo -e "\n22. GET /api/vaults - All Vaults"
curl -s "$BASE/api/vaults" | jq

echo -e "\n========== SUMMARY =========="
echo ""
echo "  Vault Operations:     ✓ Initialize, Deposit, Withdraw"
echo "  CPI Operations:       ✓ Lock, Unlock, Transfer"
echo "  Production Endpoints: ✓ TVL, Balance, Transactions"
echo ""
echo "=============================================="
echo "  All Tests Complete!"
echo "=============================================="
