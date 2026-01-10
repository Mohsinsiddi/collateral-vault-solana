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

Check if Docker is installed:

```bash
docker --version
docker-compose --version
```

**If not installed:**

<details>
<summary>🍎 macOS</summary>

```bash
# Download Docker Desktop from:
# https://www.docker.com/products/docker-desktop/

# Or using Homebrew:
brew install --cask docker

# Start Docker Desktop app after installation
```

</details>

<details>
<summary>🐧 Ubuntu/Debian</summary>

```bash
# Update packages
sudo apt-get update

# Install Docker
sudo apt-get install -y docker.io docker-compose

# Add user to docker group (logout/login required after)
sudo usermod -aG docker $USER

# Start Docker
sudo systemctl start docker
sudo systemctl enable docker
```

</details>

---

### 2. Solana Development Tools (Required)

Install Rust, Solana CLI, Anchor CLI, and Node.js with one command:

```bash
curl --proto '=https' --tlsv1.2 -sSfL https://solana-install.solana.workers.dev | bash
```

**Expected output:**

```
Installed Versions:

Rust: rustc 1.91.1 (ed61e7d7e 2025-11-07)
Solana CLI: solana-cli 3.0.10 (src:96c3a851; feat:3604001754, client:Agave)
Anchor CLI: anchor-cli 0.32.1
Surfpool CLI: surfpool 0.12.0
Node.js: v24.10.0
Yarn: 1.22.1
```

Verify installation:

```bash
solana --version
anchor --version
```

Configure for localhost:

```bash
solana config set --url localhost
```

---

## 🚀 Quick Start

### Step 1: Clone Repository

```bash
git clone <repo-url>
cd collateral-vault
```

### Step 2: Start Solana Validator

Open **Terminal 1**:

```bash
solana-test-validator
```

Wait until you see:
```
JSON RPC URL: http://127.0.0.1:8899   ← Validator is ready!
```

> ⚠️ Keep this terminal running!

### Step 3: Start Services

Open **Terminal 2**:

```bash
./scripts/start.sh
```

The start script will:
1. ✅ Check validator is running
2. ✅ Build & deploy program (if needed)
3. ✅ Start PostgreSQL (Docker)
4. ✅ Start Backend API (Docker)
5. ✅ Wait for services to be ready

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
# Stop Docker services
./scripts/stop.sh

# Stop validator: Press Ctrl+C in Terminal 1
```

---

## 📡 Services

| Service | URL | Description |
|---------|-----|-------------|
| **Validator** | http://localhost:8899 | Solana test validator |
| **Backend API** | http://localhost:8080 | REST API |
| **WebSocket** | ws://localhost:8080/ws | Real-time updates |
| **PostgreSQL** | localhost:5432 | Database |

---

## 🏗 Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      Your Machine                           │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│   ┌─────────────────────────────────────┐                  │
│   │      solana-test-validator          │  ← Runs locally  │
│   │           :8899                     │                  │
│   └──────────────────┬──────────────────┘                  │
│                      │                                      │
│   ═══════════════════╪════════════════════ Docker ═══════  │
│                      │                                      │
│   ┌──────────────────▼──────────────────┐                  │
│   │         Backend API                 │                  │
│   │           :8080                     │                  │
│   │                                     │                  │
│   │  ┌─────────────┐ ┌──────────────┐  │                  │
│   │  │VaultManager │ │BalanceTracker│  │                  │
│   │  └─────────────┘ └──────────────┘  │                  │
│   │  ┌─────────────┐ ┌──────────────┐  │                  │
│   │  │ CPIManager  │ │ VaultMonitor │  │                  │
│   │  └─────────────┘ └──────────────┘  │                  │
│   └──────────────────┬──────────────────┘                  │
│                      │                                      │
│   ┌──────────────────▼──────────────────┐                  │
│   │         PostgreSQL                  │                  │
│   │           :5432                     │                  │
│   │                                     │                  │
│   │  Tables: vaults, transactions,      │                  │
│   │  balance_snapshots, audit_logs,     │                  │
│   │  reconciliation_logs, config        │                  │
│   └─────────────────────────────────────┘                  │
│                                                             │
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
├── tests/                        # Anchor tests
├── scripts/                      # Helper scripts
│   ├── start.sh                 # Start all services
│   ├── stop.sh                  # Stop services
│   └── test-api.sh              # Run API tests
├── docker-compose.yml           # Docker config
└── Dockerfile.backend           # Backend container
```

---

## 📚 API Documentation

See [Backend API Documentation](./backend/docs/API.md) for complete endpoint details.

### Quick Reference

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/health` | Health check |
| GET | `/vault/balance/:user` | Get vault balance |
| GET | `/vault/transactions/:user` | Transaction history |
| GET | `/vault/tvl` | Total Value Locked |
| POST | `/vault/lock` | Lock collateral (CPI) |
| POST | `/vault/unlock` | Unlock collateral (CPI) |
| POST | `/vault/transfer` | Transfer between vaults |
| WS | `/ws` | WebSocket real-time updates |

---

## 🔧 Useful Commands

```bash
# View all logs
docker-compose logs -f

# View backend logs only
docker-compose logs -f backend

# Restart backend
docker-compose restart backend

# Clean everything and start fresh
./scripts/stop.sh
docker-compose down -v
rm -rf test-ledger
solana-test-validator  # Terminal 1
./scripts/start.sh     # Terminal 2
```

---

## 🧪 Manual API Testing

```bash
# Health check
curl http://localhost:8080/api/health | jq

# Get TVL
curl http://localhost:8080/vault/tvl | jq

# Get all vaults
curl http://localhost:8080/api/vaults | jq
```

---

## 🐛 Troubleshooting

<details>
<summary>❌ "Validator not running" error</summary>

Make sure validator is running in Terminal 1:
```bash
solana-test-validator
```

Check it's accessible:
```bash
curl http://localhost:8899/health
# Should return: ok
```

</details>

<details>
<summary>❌ Docker permission denied</summary>

Add user to docker group:
```bash
sudo usermod -aG docker $USER
```
Then logout and login again.

</details>

<details>
<summary>❌ Port already in use</summary>

Stop existing services:
```bash
docker-compose down
lsof -i :8080  # Find process using port
kill -9 <PID>  # Kill it
```

</details>

<details>
<summary>❌ solana/anchor command not found</summary>

Re-run the installer:
```bash
curl --proto '=https' --tlsv1.2 -sSfL https://solana-install.solana.workers.dev | bash
```

Then restart your terminal or run:
```bash
source ~/.bashrc  # or source ~/.zshrc for macOS
```

</details>

<details>
<summary>❌ Program deployment fails</summary>

Reset validator and redeploy:
```bash
# Stop validator (Ctrl+C)
rm -rf test-ledger
solana-test-validator  # Start fresh

# In another terminal:
anchor build
anchor deploy
```

</details>

---

## 📄 License

Private - GoQuant Technical Assignment

---

## 👤 Author

**Mohsin** - Senior Blockchain Developer