# Backend API Documentation

## Base URL

```
http://localhost:8080
```

## WebSocket

```
ws://localhost:8080/ws
```

---

## Health & Status

### GET `/api/health`

System health check.

**Response:**
```json
{
  "success": true,
  "data": {
    "status": "ok",
    "program_id": "DGsWtk49ywqAJ8tzib4DiFtBPc9tBqdR2RDcyB5vZFAA",
    "solana_connected": true,
    "db_connected": true
  },
  "error": null
}
```

### GET `/api/vaults`

Get all vaults.

**Response:**
```json
{
  "success": true,
  "data": [
    {
      "id": 1,
      "owner": "9F3KHQf2tJwcuwNxZugKgFnXeS7kyYhAvf16NSJHQjv8",
      "vault_address": "DBzh31RpY9NZDFCGePvnfYAyMqK1wJ9GnYRUgN9U7Y4J",
      "token_account": "86e6ZLqRLnR5miWBXRAjGhEwgQ6JjQQc9LET2e3Zvhu9",
      "total_balance": 75000000,
      "locked_balance": 25000000,
      "available_balance": 50000000,
      "total_deposited": 100000000,
      "total_withdrawn": 25000000,
      "created_at": "2026-01-10T08:41:38.078913Z",
      "updated_at": "2026-01-10T08:41:40.207859Z"
    }
  ],
  "error": null
}
```

---

## Vault Operations (Production Endpoints)

These endpoints return **unsigned transactions** for client-side signing.

### GET `/vault/balance/:user`

Get vault balance for a user.

**Parameters:**
| Name | Type | Description |
|------|------|-------------|
| `user` | string | User's public key (base58) |

**Response:**
```json
{
  "success": true,
  "data": {
    "owner": "9F3KHQf2tJwcuwNxZugKgFnXeS7kyYhAvf16NSJHQjv8",
    "vault_address": "DBzh31RpY9NZDFCGePvnfYAyMqK1wJ9GnYRUgN9U7Y4J",
    "total_balance": 75000000,
    "locked_balance": 25000000,
    "available_balance": 50000000
  },
  "error": null
}
```

**Balance Fields:**
- `total_balance`: Total USDT in vault (in lamports, 6 decimals)
- `locked_balance`: Amount locked as margin
- `available_balance`: Amount available for withdrawal

---

### GET `/vault/transactions/:user`

Get transaction history for a user.

**Parameters:**
| Name | Type | Description |
|------|------|-------------|
| `user` | string | User's public key (base58) |

**Response:**
```json
{
  "success": true,
  "data": [
    {
      "id": 1,
      "vault_id": 1,
      "tx_type": "deposit",
      "amount": 100000000,
      "signature": "5hnaziVYxbqVhfZXSy9MW7h9td3pEAHYrvR99CUAqfLAUdQxFfjhYSwfuieLYsAtEMkxxRvq9mJxWZpcGfBUeokN",
      "status": "confirmed",
      "created_at": "2026-01-10T08:41:38.123456Z"
    },
    {
      "id": 2,
      "vault_id": 1,
      "tx_type": "lock",
      "amount": 50000000,
      "signature": "2Qc62vP8jUmqH7Me4Anj9VUb5b5KpAf8ZMApu48H7Evmp2ScmYERWrZc2MgEz3Cin1yxinzbNJCCj1hdV36nE9sY",
      "status": "confirmed",
      "created_at": "2026-01-10T08:41:39.123456Z"
    }
  ],
  "error": null
}
```

**Transaction Types:**
- `deposit` - User deposited USDT
- `withdraw` - User withdrew USDT
- `lock` - Collateral locked for margin
- `unlock` - Collateral unlocked
- `transfer_in` - Received from another vault
- `transfer_out` - Sent to another vault

---

### GET `/vault/tvl`

Get Total Value Locked across all vaults.

**Response:**
```json
{
  "success": true,
  "data": {
    "total_tvl": 75000000,
    "vault_count": 1
  },
  "error": null
}
```

---

### POST `/vault/initialize`

Initialize a new vault for user. Returns unsigned transaction.

**Request Body:**
```json
{
  "user": "9F3KHQf2tJwcuwNxZugKgFnXeS7kyYhAvf16NSJHQjv8",
  "mint": "FDCEfhpbTXxw87xvj8LMkxCL3CCGfRgpzsJwd3zyZxbL"
}
```

**Response:**
```json
{
  "success": true,
  "data": {
    "transaction": "base64_encoded_unsigned_transaction",
    "vault_address": "DBzh31RpY9NZDFCGePvnfYAyMqK1wJ9GnYRUgN9U7Y4J"
  },
  "error": null
}
```

---

### POST `/vault/deposit`

Create deposit transaction. Returns unsigned transaction.

**Request Body:**
```json
{
  "user": "9F3KHQf2tJwcuwNxZugKgFnXeS7kyYhAvf16NSJHQjv8",
  "amount": 100000000
}
```

**Response:**
```json
{
  "success": true,
  "data": {
    "transaction": "base64_encoded_unsigned_transaction"
  },
  "error": null
}
```

---

### POST `/vault/withdraw`

Create withdrawal transaction. Returns unsigned transaction.

**Request Body:**
```json
{
  "user": "9F3KHQf2tJwcuwNxZugKgFnXeS7kyYhAvf16NSJHQjv8",
  "amount": 25000000
}
```

**Response:**
```json
{
  "success": true,
  "data": {
    "transaction": "base64_encoded_unsigned_transaction"
  },
  "error": null
}
```

---

### POST `/vault/lock`

Lock collateral for margin position (CPI operation).

**Request Body:**
```json
{
  "user": "9F3KHQf2tJwcuwNxZugKgFnXeS7kyYhAvf16NSJHQjv8",
  "amount": 50000000
}
```

**Response:**
```json
{
  "success": true,
  "data": {
    "signature": "2Qc62vP8jUmqH7Me4Anj9VUb5b5KpAf8ZMApu48H7Evmp2ScmYERWrZc2MgEz3Cin1yxinzbNJCCj1hdV36nE9sY"
  },
  "error": null
}
```

---

### POST `/vault/unlock`

Unlock collateral from margin position (CPI operation).

**Request Body:**
```json
{
  "user": "9F3KHQf2tJwcuwNxZugKgFnXeS7kyYhAvf16NSJHQjv8",
  "amount": 25000000
}
```

**Response:**
```json
{
  "success": true,
  "data": {
    "signature": "485yNMQ3kzB1ciC9Q9A19HBrHkTDMGSaFwJ1j5LuZW8vkSAfhQJkBWg3yCWjoRPcUuyCNX6pRUwe6jnQ6YMDVaRG"
  },
  "error": null
}
```

---

### POST `/vault/transfer`

Transfer collateral between vaults (CPI operation for settlements/liquidations).

**Request Body:**
```json
{
  "from": "user1",
  "to": "user2",
  "amount": 10000000
}
```

**Response:**
```json
{
  "success": true,
  "data": {
    "signature": "4eYtCXpdeBQq1vG93yu515Cw6rKtBSaCcmszaVH8RNxPocViJC9VpW4NUHLBDpBwMDf3TgPfCkp5W57jNzvxMA6u"
  },
  "error": null
}
```

---

## Test Endpoints (Development Only)

These endpoints auto-sign transactions for testing purposes.

### GET `/test/health`

Get test keypair info.

**Response:**
```json
{
  "success": true,
  "data": {
    "status": "test endpoints ready",
    "admin": "sZ5sgxepy3ougzCEDe1cQNeFHqpTDHWNRDizm1g91dE",
    "user1": "9F3KHQf2tJwcuwNxZugKgFnXeS7kyYhAvf16NSJHQjv8",
    "user2": "CCNcQawixk9ApApXVW9FhRcGpziRBjeqFb3PCaXd9zks"
  },
  "error": null
}
```

### POST `/test/airdrop/:user`

Airdrop SOL to test user.

**Parameters:**
- `user`: `user1` or `user2`

### POST `/test/create-mint`

Create USDT test mint.

### POST `/test/mint-tokens/:user`

Mint test USDT tokens.

**Body:**
```json
{
  "amount": 1000000000000
}
```

### POST `/test/initialize-vault/:user`

Initialize vault for test user.

### POST `/test/deposit`

Test deposit with auto-signing.

**Body:**
```json
{
  "user": "user1",
  "amount": 100000000
}
```

### POST `/test/withdraw`

Test withdrawal with auto-signing.

### POST `/test/lock`

Test lock with auto-signing.

### POST `/test/unlock`

Test unlock with auto-signing.

### GET `/test/balance/:user`

Get balance for test user (`user1` or `user2`).

---

## WebSocket API

### Connection

```javascript
const ws = new WebSocket('ws://localhost:8080/ws');

ws.onopen = () => {
  console.log('Connected');
};

ws.onmessage = (event) => {
  const data = JSON.parse(event.data);
  console.log('Received:', data);
};
```

### Message Types

#### Balance Update

Sent when a vault balance changes.

```json
{
  "type": "balance_update",
  "data": {
    "owner": "9F3KHQf2tJwcuwNxZugKgFnXeS7kyYhAvf16NSJHQjv8",
    "total_balance": 75000000,
    "locked_balance": 25000000,
    "available_balance": 50000000
  }
}
```

#### Transaction Notification

Sent when a transaction is confirmed.

```json
{
  "type": "transaction",
  "data": {
    "tx_type": "deposit",
    "owner": "9F3KHQf2tJwcuwNxZugKgFnXeS7kyYhAvf16NSJHQjv8",
    "amount": 100000000,
    "signature": "5hnaziVYxbqVhfZXSy9MW7h9td3pEAHYrvR99CUAqfLAUdQxFfjhYSwfuieLYsAtEMkxxRvq9mJxWZpcGfBUeokN"
  }
}
```

#### TVL Update

Sent every minute with current TVL.

```json
{
  "type": "tvl_update",
  "data": {
    "total_tvl": 75000000,
    "vault_count": 2
  }
}
```

---

## Error Responses

All endpoints return errors in this format:

```json
{
  "success": false,
  "data": null,
  "error": "Error message describing what went wrong"
}
```

### Common Error Codes

| Error | Description |
|-------|-------------|
| `Vault not found` | User doesn't have a vault |
| `Insufficient balance` | Not enough available balance |
| `Insufficient locked balance` | Can't unlock more than locked |
| `Amount too small` | Below minimum (1 USDT) |
| `Unauthorized` | Caller not authorized |

---

## Database Schema

### Tables

| Table | Description |
|-------|-------------|
| `vaults` | User vault accounts |
| `transactions` | Transaction history |
| `balance_snapshots` | Hourly balance snapshots |
| `reconciliation_logs` | On-chain vs off-chain reconciliation |
| `audit_logs` | Full audit trail |
| `config` | System configuration |

### Vaults Table

| Column | Type | Description |
|--------|------|-------------|
| `id` | SERIAL | Primary key |
| `owner` | VARCHAR(64) | User's public key |
| `vault_address` | VARCHAR(64) | Vault PDA address |
| `token_account` | VARCHAR(64) | Vault token account |
| `total_balance` | BIGINT | Total balance |
| `locked_balance` | BIGINT | Locked balance |
| `available_balance` | BIGINT | Available balance |
| `total_deposited` | BIGINT | Lifetime deposits |
| `total_withdrawn` | BIGINT | Lifetime withdrawals |
| `created_at` | TIMESTAMP | Creation time |
| `updated_at` | TIMESTAMP | Last update time |

---

## Rate Limits

| Endpoint Type | Limit |
|---------------|-------|
| Read (GET) | 100 req/min |
| Write (POST) | 30 req/min |
| WebSocket | 10 connections/IP |

---

## Examples

### cURL Examples

```bash
# Health check
curl -X GET http://localhost:8080/api/health

# Get balance
curl -X GET http://localhost:8080/vault/balance/9F3KHQf2tJwcuwNxZugKgFnXeS7kyYhAvf16NSJHQjv8

# Get TVL
curl -X GET http://localhost:8080/vault/tvl

# Lock collateral
curl -X POST http://localhost:8080/vault/lock \
  -H "Content-Type: application/json" \
  -d '{"user":"9F3KHQf2tJwcuwNxZugKgFnXeS7kyYhAvf16NSJHQjv8","amount":50000000}'

# Transfer
curl -X POST http://localhost:8080/vault/transfer \
  -H "Content-Type: application/json" \
  -d '{"from":"user1","to":"user2","amount":10000000}'
```

### JavaScript Example

```javascript
// Fetch balance
const response = await fetch('http://localhost:8080/vault/balance/9F3KHQ...');
const { success, data, error } = await response.json();

if (success) {
  console.log('Balance:', data.available_balance / 1e6, 'USDT');
} else {
  console.error('Error:', error);
}

// WebSocket subscription
const ws = new WebSocket('ws://localhost:8080/ws');

ws.onmessage = (event) => {
  const { type, data } = JSON.parse(event.data);
  
  switch (type) {
    case 'balance_update':
      updateUI(data);
      break;
    case 'transaction':
      showNotification(data);
      break;
    case 'tvl_update':
      updateTVL(data);
      break;
  }
};
```