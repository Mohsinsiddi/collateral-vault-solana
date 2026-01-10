# Collateral Vault - GoQuant Assignment

## Quick Start

### Prerequisites
- Docker & Docker Compose
- Solana CLI (solana-test-validator)
- Anchor CLI (for building)

### Run

```bash
# Terminal 1: Start validator
solana-test-validator

# Terminal 2: Start services & test
./scripts/start.sh
./scripts/test-api.sh
```

### Stop

```bash
./scripts/stop.sh
# Then Ctrl+C in validator terminal
```

## Services

| Service | Port | Description |
|---------|------|-------------|
| Validator | 8899 | Solana test validator (local) |
| Backend | 8080 | REST API + WebSocket |
| PostgreSQL | 5432 | Database (Docker) |

## API Endpoints

- `GET /api/health` - Health check
- `GET /vault/balance/:user` - Get balance
- `GET /vault/tvl` - Total value locked
- `POST /vault/lock` - Lock collateral
- `POST /vault/unlock` - Unlock collateral
- `POST /vault/transfer` - Transfer between vaults
- `WS /ws` - WebSocket updates

## Architecture

```
┌─────────────────────────────────────────────┐
│              Your Machine                   │
├─────────────────────────────────────────────┤
│                                             │
│  ┌─────────────────┐                        │
│  │ solana-test-    │  ← Run locally         │
│  │ validator :8899 │                        │
│  └────────┬────────┘                        │
│           │                                 │
│  ─────────┼─────────── Docker ───────────   │
│           │                                 │
│  ┌────────▼────────┐  ┌─────────────────┐  │
│  │  Backend :8080  │──│ PostgreSQL:5432 │  │
│  └─────────────────┘  └─────────────────┘  │
│                                             │
└─────────────────────────────────────────────┘
```
