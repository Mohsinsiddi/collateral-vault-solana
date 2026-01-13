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
| **Dashboard** | Web UI at http://localhost:8080 |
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
solana config set --url localhost
solana-keygen new        # If you don't have one
solana address           # Verify
```

---

### 5. Sync Program IDs (First Time Only)

```bash
anchor keys sync
anchor build
```

---

## ⚠️ Important: Clean Before Starting

**If you have existing Docker containers, clean them first:**

```bash
# Option 1: Use clean script
./scripts/clean.sh

# Option 2: Manual cleanup
docker rm -f vault-postgres vault-backend 2>/dev/null
docker volume rm collateral-vault_postgres-data 2>/dev/null
rm -rf test-ledger
```

---

## ✅ Pre-flight Check

**Run this to verify your machine is ready:**

```bash
chmod +x scripts/*.sh
./scripts/check.sh
```

This checks:
- ✅ Docker installed & running
- ✅ No conflicting containers
- ✅ Ports available (5432, 8080, 8899)
- ✅ Solana CLI version (>= 1.18.0)
- ✅ Anchor CLI version (>= 0.29.0)
- ✅ Program built & IDs synced
- ✅ All scripts executable

---

## 🚀 Quick Start

### Step 1: Clone & Clean

```bash
git clone <repo-url>
cd collateral-vault

# Make scripts executable
chmod +x scripts/*.sh

# Clean any existing containers
./scripts/clean.sh
```

### Step 2: Pre-flight Check

```bash
./scripts/check.sh
```

### Step 3: Start Validator (Terminal 1)

```bash
solana-test-validator
```

Wait for:
```
JSON RPC URL: http://127.0.0.1:8899   ← Ready!
```

### Step 4: Start Services (Terminal 2)

```bash
./scripts/start.sh
```

### Step 5: Run Tests

```bash
./scripts/test-api.sh
```

### Step 6: Open Dashboard

```bash
open http://localhost:8080
```

---

## 🛑 Stop Services

```bash
./scripts/stop.sh        # Stop Docker
# Ctrl+C in Terminal 1   # Stop validator
```

---

## 🧹 Full Reset

If something goes wrong, clean everything:

```bash
./scripts/clean.sh       # Removes containers, volumes, ledger
```

Then start fresh from Step 3.

---

## 📡 Services

| Service | URL |
|---------|-----|
| **Dashboard** | http://localhost:8080 |
| Backend API | http://localhost:8080/api |
| WebSocket | ws://localhost:8080/ws |
| Validator | http://localhost:8899 |
| PostgreSQL | localhost:5432 |

---

## 🖥️ Dashboard Features

Visit **http://localhost:8080** to see:

| Feature | Description |
|---------|-------------|
| **Stats Overview** | TVL, Vault Count, Transactions |
| **Status Indicators** | Solana ✅, Database ✅, WebSocket ✅ |
| **Search by Address** | Enter wallet address → see balance + transactions |
| **All Vaults Table** | All vaults stored in database |
| **WebSocket Feed** | Real-time updates as transactions happen |
| **API Test Buttons** | Test any endpoint directly from UI |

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
│   │     ┌──────────────────────┐        │                  │
│   │     │   Dashboard (HTML)   │        │                  │
│   │     └──────────────────────┘        │                  │
│   │  ┌─────────────┐ ┌──────────────┐   │                  │
│   │  │VaultManager │ │BalanceTracker│   │                  │
│   │  │ CPIManager  │ │ VaultMonitor │   │                  │
│   │  └─────────────┘ └──────────────┘   │                  │
│   └──────────────────┬──────────────────┘                  │
│                      │                                      │
│   ┌──────────────────▼──────────────────┐                  │
│   │       PostgreSQL :5432              │                  │
│   │  ┌────────────────────────────────┐ │                  │
│   │  │ vaults | transactions | audit  │ │                  │
│   │  │ snapshots | reconciliation     │ │                  │
│   │  └────────────────────────────────┘ │                  │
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
│       ├── api/                 # REST endpoints + Dashboard
│       ├── db/                  # Database layer
│       ├── solana/              # Solana client
│       ├── services/            # Business logic
│       └── websocket/           # Real-time updates
├── migrations/                   # SQL migrations
├── tests/                        # Anchor tests (27 tests)
├── scripts/
│   ├── check.sh                 # Pre-flight check
│   ├── clean.sh                 # Clean containers/volumes
│   ├── start.sh                 # Start services
│   ├── stop.sh                  # Stop services
│   └── test-api.sh              # API tests
├── docker-compose.yml
└── Dockerfile.backend
```

---

## 📚 API Documentation

See [backend/docs/API.md](./backend/docs/API.md) for full API documentation.

### Quick Reference

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/` | Dashboard (HTML) |
| GET | `/api/health` | Health check |
| GET | `/api/vaults` | List all vaults (DB) |
| GET | `/vault/balance/:user` | Get balance (on-chain) |
| GET | `/vault/transactions/:user` | Transaction history (DB) |
| GET | `/vault/tvl` | Total Value Locked |
| POST | `/vault/lock` | Lock collateral |
| POST | `/vault/unlock` | Unlock collateral |
| WS | `/ws` | Real-time updates |

---

## 🔌 WebSocket Testing

```bash
# Install
brew install websocat    # macOS
# OR
npm install -g wscat

# Connect
websocat ws://localhost:8080/ws
```

**4 Terminals Setup for Full Demo:**

| Terminal | Command | Purpose |
|----------|---------|---------|
| **1** | `solana-test-validator` | Validator |
| **2** | `./scripts/start.sh` | Backend + DB |
| **3** | `websocat ws://localhost:8080/ws` | Watch WebSocket |
| **4** | `./scripts/test-api.sh` | Run tests |

---

## 🔧 Useful Commands

```bash
# Pre-flight check
./scripts/check.sh

# Clean everything
./scripts/clean.sh

# View logs
docker-compose logs -f backend

# Restart backend
docker-compose restart backend

# Connect to database
docker exec -it vault-postgres psql -U postgres -d collateral_vault

# View vault data
SELECT owner, total_balance/1000000.0 as usdt FROM vaults;
```

---

## 🐛 Troubleshooting

| Error | Solution |
|-------|----------|
| "Container name already in use" | Run `./scripts/clean.sh` |
| "Port in use" | Run `./scripts/clean.sh` or `lsof -i :8080` |
| "Validator not running" | Run `solana-test-validator` in Terminal 1 |
| "Docker permission denied" | Run `sudo usermod -aG docker $USER` then logout/login |
| "Program ID mismatch" | Run `anchor keys sync && anchor build` |
| "Command not found" | Re-run installer (see Prerequisites) |

---

## 📄 License

Private - GoQuant Technical Assignment

---

## 👤 Author

**Mohsin** - Senior Blockchain Developer