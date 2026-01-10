#!/bin/bash
BASE="http://localhost:8080"

echo "=============================================="
echo "  Collateral Vault API Tests"
echo "=============================================="

echo -e "\n1. Health Check"
curl -s "$BASE/api/health" | jq

echo -e "\n2. Test Endpoints Ready"
curl -s "$BASE/test/health" | jq

echo -e "\n3. Airdrop SOL"
curl -s -X POST "$BASE/test/airdrop/user1" | jq

echo -e "\n4. Create USDT Mint"
curl -s -X POST "$BASE/test/create-mint" | jq

echo -e "\n5. Mint Tokens"
curl -s -X POST "$BASE/test/mint-tokens/user1" -H "Content-Type: application/json" -d '{"amount":1000000000000}' | jq

echo -e "\n6. Initialize Vault"
curl -s -X POST "$BASE/test/initialize-vault/user1" | jq

echo -e "\n7. Deposit 100 USDT"
curl -s -X POST "$BASE/test/deposit" -H "Content-Type: application/json" -d '{"amount":100000000,"user":"user1"}' | jq

echo -e "\n8. Get Balance"
curl -s "$BASE/test/balance/user1" | jq

echo -e "\n9. Lock 50 USDT (CPI)"
curl -s -X POST "$BASE/test/lock" -H "Content-Type: application/json" -d '{"amount":50000000,"user":"user1"}' | jq

echo -e "\n10. Balance After Lock"
curl -s "$BASE/test/balance/user1" | jq

echo -e "\n11. Unlock 25 USDT (CPI)"
curl -s -X POST "$BASE/test/unlock" -H "Content-Type: application/json" -d '{"amount":25000000,"user":"user1"}' | jq

echo -e "\n12. Withdraw 25 USDT"
curl -s -X POST "$BASE/test/withdraw" -H "Content-Type: application/json" -d '{"amount":25000000,"user":"user1"}' | jq

echo -e "\n13. Final Balance"
curl -s "$BASE/test/balance/user1" | jq

echo -e "\n14. TVL"
curl -s "$BASE/vault/tvl" | jq

echo -e "\n15. All Vaults"
curl -s "$BASE/api/vaults" | jq

echo -e "\n=============================================="
echo "  All Tests Complete!"
echo "=============================================="
