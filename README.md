# Collateral Vault Management System

A production-ready Collateral Vault Management System for a decentralized perpetual futures exchange on Solana.

> ✅ **Tested on**: MacBook Pro M1/M2 (macOS Sonoma), Ubuntu 22.04

---

## 🎯 Overview

Secure, non-custodial management of user collateral (USDT) featuring:

| Component | Description |
|-----------|-------------|
| **Smart Contract** | Anchor program with 9 instructions, 27 tests |
| **Backend API** | Rust/Actix-web REST API + WebSocket |
| **Database** | PostgreSQL with 6 tables |
| **Services** | VaultManager, BalanceTracker, CPIManager, VaultMonitor |

---

## 📋 Prerequisites

### 1. Docker (Required)

Check if installed:
```bash
docker --version        # Need >= 20.0.0
docker-compose --version
```

**Install Docker:**

| OS | Command |
|----|---------|
| macOS | `brew install --cask docker` then start Docker Desktop |
| Ubuntu | `sudo apt-get install -y docker.io docker-compose && sudo usermod -aG docker $USER` |

---

### 2. Solana Development Tools (Required)

**One command installs everything** (Rust, Solana CLI, Anchor CLI, Node.js):

```bash
curl --proto '=https' --tlsv1.2 -sSfL https://solana-install.solana.workers.dev | bash
```

Expected output:
```
Installed Versions:
Rust: rustc 1.91.1
Solana CLI: solana-cli 3.0.10
Anchor CLI: anchor-cli 0.32.1
Node.js: v24.10.0
```

---

### 3. jq - JSON Parser (Required)

```bash
# macOS
brew install jq

# Ubuntu
sudo apt-get install -y jq
```

---

### 4. Solana Wallet Setup (Required)

```bash
# Set to localhost
solana config set --url localhost

# Create keypair (if you don't have one)
solana-keygen new

# Verify
solana config get
solana address
```

---

### 5. Sync Program IDs (Required - First Time Only)

```bash
# Sync program ID across all files
anchor keys sync

# Rebuild with synced ID
anchor build
```

---

## ✅ Pre-flight Check

**Run this first to verify your machine is ready:**

```bash
chmod +x scripts/check.sh
./scripts/check.sh
```

This checks:
- ✅ Docker installed & running
- ✅ Solana CLI version (>= 1.18.0)
- ✅ Anchor CLI version (>= 0.29.0)
- ✅ Rust/Cargo installed (>= 1.70.0)
- ✅ jq installed
- ✅ Solana config (localhost)
- ✅ Keypair exists
- ✅ Program built (`anchor build`)
- ✅ Program IDs synced (`anchor keys sync`)
- ✅ Docker files exist
- ✅ Scripts executable

---

## 🚀 Quick Start

### Step 1: Clone & Check

```bash
git clone <repo-url>
cd collateral-vault

# Verify machine is ready
./scripts/check.sh
```

### Step 2: Start Validator (Terminal 1)

```bash
solana-test-validator
```

Wait for:
```
JSON RPC URL: http://127.0.0.1:8899   ← Ready!
```

### Step 3: Start Services (Terminal 2)

```bash
./scripts/start.sh
```

### Step 4: Run Tests

```bash
./scripts/test-api.sh
```

Expected output:
```
==============================================
  Collateral Vault API Tests
==============================================

1. Health Check           ✅
2. Airdrop SOL            ✅
3. Create USDT Mint       ✅
4. Mint Tokens            ✅
5. Initialize Vault       ✅
6. Deposit 100 USDT       ✅
7. Lock 50 USDT (CPI)     ✅
8. Unlock 25 USDT (CPI)   ✅
9. Withdraw 25 USDT       ✅
10. TVL                   ✅
11. All Vaults            ✅

==============================================
  All Tests Complete!
==============================================
```

---

## 🛑 Stop Services

```bash
./scripts/stop.sh        # Stop Docker
# Ctrl+C in Terminal 1   # Stop validator
```

---

## 📡 Services

| Service | URL |
|---------|-----|
| Validator | http://localhost:8899 |
| Backend API | http://localhost:8080 |
| WebSocket | ws://localhost:8080/ws |
| PostgreSQL | localhost:5432 |

---

## 🏗 Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      Your Machine                           │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│   ┌─────────────────────────────────────┐                  │
│   │      solana-test-validator          │  ← Local         │
│   │           :8899                     │                  │
│   └──────────────────┬──────────────────┘                  │
│                      │                                      │
│   ═══════════════════╪════════════════════ Docker ═══════  │
│                      │                                      │
│   ┌──────────────────▼──────────────────┐                  │
│   │         Backend API :8080           │                  │
│   │  ┌─────────────┐ ┌──────────────┐   │                  │
│   │  │VaultManager │ │BalanceTracker│   │                  │
│   │  │ CPIManager  │ │ VaultMonitor │   │                  │
│   │  └─────────────┘ └──────────────┘   │                  │
│   └──────────────────┬──────────────────┘                  │
│                      │                                      │
│   ┌──────────────────▼──────────────────┐                  │
│   │       PostgreSQL :5432              │                  │
│   └─────────────────────────────────────┘                  │
└─────────────────────────────────────────────────────────────┘
```

---

## 📁 Project Structure

```
collateral-vault/
├── programs/collateral-vault/    # Anchor smart contract
│   └── src/
│       ├── lib.rs               # Program entry
│       ├── state/               # Account structures
│       ├── instructions/        # 9 instructions
│       └── errors.rs            # Custom errors
├── backend/                      # Rust backend
│   └── src/
│       ├── main.rs              # Server entry
│       ├── api/                 # REST endpoints
│       ├── db/                  # Database layer
│       ├── solana/              # Solana client
│       ├── services/            # Business logic
│       └── websocket/           # Real-time updates
├── migrations/                   # SQL migrations
├── tests/                        # Anchor tests (27 tests)
├── scripts/
│   ├── check.sh                 # Pre-flight check
│   ├── start.sh                 # Start services
│   ├── stop.sh                  # Stop services
│   └── test-api.sh              # API tests
├── docker-compose.yml
└── Dockerfile.backend
```

---

## 📚 Documentation

- [Backend API Documentation](./backend/docs/API.md)

### API Quick Reference

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/health` | Health check |
| GET | `/vault/balance/:user` | Get balance |
| GET | `/vault/transactions/:user` | Transaction history |
| GET | `/vault/tvl` | Total Value Locked |
| POST | `/vault/lock` | Lock collateral |
| POST | `/vault/unlock` | Unlock collateral |
| POST | `/vault/transfer` | Transfer between vaults |
| WS | `/ws` | Real-time updates |

---

## 🔌 WebSocket Testing

### Option 1: Using websocat (Recommended)

```bash
# Install websocat
# macOS
brew install websocat

# Ubuntu
sudo apt-get install -y websocat
# OR download from: https://github.com/vi/websocat/releases
```

**Connect to WebSocket:**

```bash
websocat ws://localhost:8080/ws
```

You'll see real-time updates:
```json
{"type":"balance_update","data":{"owner":"9F3K...","total_balance":75000000}}
{"type":"transaction","data":{"tx_type":"deposit","amount":100000000}}
{"type":"tvl_update","data":{"total_tvl":75000000,"vault_count":1}}
```

### Option 2: Using wscat (Node.js)

```bash
# Install
npm install -g wscat

# Connect
wscat -c ws://localhost:8080/ws
```

### Option 3: Browser Console

Open browser DevTools (F12) → Console:

```javascript
const ws = new WebSocket('ws://localhost:8080/ws');
ws.onmessage = (e) => console.log(JSON.parse(e.data));
ws.onopen = () => console.log('Connected!');
```

### Option 4: Open Multiple Terminals (macOS)

```bash
# Terminal 1: Validator
solana-test-validator

# Terminal 2: Services
./scripts/start.sh

# Terminal 3: WebSocket listener
websocat ws://localhost:8080/ws

# Terminal 4: Run tests (watch Terminal 3 for updates)
./scripts/test-api.sh
```

**Quick macOS tip:** Use `Cmd + T` to open new tab in Terminal, or `Cmd + N` for new window.

---

## 🔧 Useful Commands

```bash
# Pre-flight check
./scripts/check.sh

# View logs
docker-compose logs -f backend

# Restart backend
docker-compose restart backend

# Clean restart
./scripts/stop.sh
docker-compose down -v
rm -rf test-ledger
# Then start fresh
```

---

## 🐛 Troubleshooting

| Error | Solution |
|-------|----------|
| "Validator not running" | Run `solana-test-validator` in Terminal 1 |
| "Docker permission denied" | Run `sudo usermod -aG docker $USER` then logout/login |
| "Port in use" | Run `docker-compose down` and `lsof -i :8080` |
| "Command not found" | Re-run installer (see Prerequisites) |
| "Program ID mismatch" | Run `anchor keys sync && anchor build` |

---

## 📄 License

Private - GoQuant Technical Assignment

---

## 👤 Author

**Mohsin** - Senior Blockchain Developer