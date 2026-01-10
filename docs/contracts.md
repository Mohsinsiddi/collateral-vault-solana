# Collateral Vault Smart Contract Documentation

> Collateral Vault Management System for GoQuant Perpetual Futures DEX

## Table of Contents

1. [Overview](#overview)
2. [Architecture](#architecture)
3. [Account Structures](#account-structures)
4. [Instructions](#instructions)
5. [Events](#events)
6. [Error Codes](#error-codes)
7. [PDA Derivations](#pda-derivations)
8. [Security Model](#security-model)
9. [Local Development](#local-development)
10. [Testing](#testing)
11. [Backend Integration](#backend-integration)

---

## Overview

The Collateral Vault program is a Solana smart contract built with Anchor framework that provides secure, non-custodial management of user collateral (USDT) for a decentralized perpetual futures exchange.

### Key Features

- **Per-user isolated vaults**: Each user has their own PDA-based vault
- **Authorized program access**: Only whitelisted programs can lock/unlock/transfer collateral
- **Real-time balance tracking**: Tracks total, locked, and available balances
- **Liquidation support**: Vault-to-vault transfers for settlements
- **Event emission**: All operations emit events for off-chain indexing

### Tech Stack

- **Framework**: Anchor 0.32.1
- **Language**: Rust
- **Network**: Solana
- **Token Standard**: SPL Token

---

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                         USERS                                    │
│                  (deposit / withdraw)                            │
└─────────────────────┬───────────────────────────────────────────┘
                      │
                      ▼
┌─────────────────────────────────────────────────────────────────┐
│                  COLLATERAL VAULT PROGRAM                        │
│                                                                  │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐              │
│  │   Vault     │  │   Vault     │  │   Vault     │   ...        │
│  │   User A    │  │   User B    │  │   User C    │              │
│  │  [PDA]      │  │  [PDA]      │  │  [PDA]      │              │
│  └─────────────┘  └─────────────┘  └─────────────┘              │
│                                                                  │
│  ┌─────────────────────────────────────────────┐                │
│  │           VAULT AUTHORITY [PDA]              │                │
│  │  - admin: Pubkey                             │                │
│  │  - authorized_programs: Vec<Pubkey>          │                │
│  └─────────────────────────────────────────────┘                │
└─────────────────────┬───────────────────────────────────────────┘
                      │
                      │ CPI (lock/unlock/transfer)
                      ▼
┌─────────────────────────────────────────────────────────────────┐
│              AUTHORIZED PROGRAMS                                 │
│  - Position Manager (margin locking)                            │
│  - Liquidation Engine (vault transfers)                         │
│  - Settlement Relayer                                           │
└─────────────────────────────────────────────────────────────────┘
```

---

## Account Structures

### VaultAuthority

Global authority account that manages the vault system.

```rust
#[account]
pub struct VaultAuthority {
    pub admin: Pubkey,                      // 32 bytes - Admin wallet
    pub authorized_programs: Vec<Pubkey>,   // 4 + (32 * 10) bytes - Whitelisted programs
    pub bump: u8,                           // 1 byte - PDA bump
    pub paused: bool,                       // 1 byte - Emergency pause
    pub total_vaults: u64,                  // 8 bytes - Vault count
}
```

**Seeds**: `[b"authority"]`

**Size**: 8 (discriminator) + 32 + 324 + 1 + 1 + 8 = **374 bytes**

---

### CollateralVault

Per-user vault account storing collateral balances.

```rust
#[account]
pub struct CollateralVault {
    pub owner: Pubkey,              // 32 bytes - User wallet
    pub token_account: Pubkey,      // 32 bytes - Vault's token account PDA
    pub token_mint: Pubkey,         // 32 bytes - USDT mint address
    pub total_balance: u64,         // 8 bytes - Total tokens in vault
    pub locked_balance: u64,        // 8 bytes - Locked for positions
    pub available_balance: u64,     // 8 bytes - Available for withdrawal
    pub total_deposited: u64,       // 8 bytes - Lifetime deposits
    pub total_withdrawn: u64,       // 8 bytes - Lifetime withdrawals
    pub created_at: i64,            // 8 bytes - Creation timestamp
    pub updated_at: i64,            // 8 bytes - Last update timestamp
    pub bump: u8,                   // 1 byte - Vault PDA bump
    pub token_account_bump: u8,     // 1 byte - Token account PDA bump
}
```

**Seeds**: `[b"vault", user.key().as_ref()]`

**Size**: 8 + 32 + 32 + 32 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 1 + 1 = **162 bytes**

---

## Instructions

### 1. initialize_authority

Initializes the global vault authority. Called once by admin.

```rust
pub fn initialize_authority(ctx: Context<InitializeAuthority>) -> Result<()>
```

**Accounts**:
| Account | Type | Description |
|---------|------|-------------|
| `authority` | `Account<VaultAuthority>` | PDA to initialize |
| `admin` | `Signer` | Admin wallet (pays rent) |
| `system_program` | `Program<System>` | System program |

**Access**: Anyone (first caller becomes admin)

**Example**:
```typescript
await program.methods
  .initializeAuthority()
  .accountsStrict({
    authority: authorityPda,
    admin: admin.publicKey,
    systemProgram: SystemProgram.programId,
  })
  .signers([admin])
  .rpc();
```

---

### 2. authorize_program

Adds a program to the authorized list.

```rust
pub fn authorize_program(ctx: Context<AuthorizeProgram>, program_id: Pubkey) -> Result<()>
```

**Accounts**:
| Account | Type | Description |
|---------|------|-------------|
| `authority` | `Account<VaultAuthority>` | Vault authority PDA |
| `admin` | `Signer` | Must be authority.admin |

**Access**: Admin only

**Errors**:
- `Unauthorized` - Caller is not admin
- `MaxProgramsReached` - Already 10 programs authorized
- `ProgramAlreadyAuthorized` - Program already in list

**Example**:
```typescript
await program.methods
  .authorizeProgram(positionManagerProgramId)
  .accountsStrict({
    authority: authorityPda,
    admin: admin.publicKey,
  })
  .signers([admin])
  .rpc();
```

---

### 3. revoke_program

Removes a program from the authorized list.

```rust
pub fn revoke_program(ctx: Context<RevokeProgram>, program_id: Pubkey) -> Result<()>
```

**Accounts**:
| Account | Type | Description |
|---------|------|-------------|
| `authority` | `Account<VaultAuthority>` | Vault authority PDA |
| `admin` | `Signer` | Must be authority.admin |

**Access**: Admin only

**Errors**:
- `Unauthorized` - Caller is not admin
- `ProgramNotFound` - Program not in list

**Example**:
```typescript
await program.methods
  .revokeProgram(compromisedProgramId)
  .accountsStrict({
    authority: authorityPda,
    admin: admin.publicKey,
  })
  .signers([admin])
  .rpc();
```

---

### 4. initialize_vault

Creates a new vault for a user with associated token account.

```rust
pub fn initialize_vault(ctx: Context<InitializeVault>) -> Result<()>
```

**Accounts**:
| Account | Type | Description |
|---------|------|-------------|
| `authority` | `Account<VaultAuthority>` | Vault authority PDA |
| `vault` | `Account<CollateralVault>` | User's vault PDA |
| `mint` | `AccountInfo` | USDT mint address |
| `vault_token_account` | `AccountInfo` | Vault's token account PDA |
| `user` | `Signer` | User wallet (pays rent) |
| `system_program` | `Program<System>` | System program |
| `token_program` | `AccountInfo` | SPL Token program |
| `rent` | `Sysvar<Rent>` | Rent sysvar |

**Access**: Any user

**PDAs Created**:
- Vault: `[b"vault", user.key()]`
- Token Account: `[b"vault_token", vault.key()]`

**Example**:
```typescript
const [vaultPda] = PublicKey.findProgramAddressSync(
  [Buffer.from("vault"), user.publicKey.toBuffer()],
  program.programId
);

const [vaultTokenPda] = PublicKey.findProgramAddressSync(
  [Buffer.from("vault_token"), vaultPda.toBuffer()],
  program.programId
);

await program.methods
  .initializeVault()
  .accountsStrict({
    authority: authorityPda,
    vault: vaultPda,
    mint: USDT_MINT,
    vaultTokenAccount: vaultTokenPda,
    user: user.publicKey,
    systemProgram: SystemProgram.programId,
    tokenProgram: TOKEN_PROGRAM_ID,
    rent: SYSVAR_RENT_PUBKEY,
  })
  .signers([user])
  .rpc();
```

---

### 5. deposit

Deposits USDT from user wallet to vault.

```rust
pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()>
```

**Accounts**:
| Account | Type | Description |
|---------|------|-------------|
| `vault` | `Account<CollateralVault>` | User's vault PDA |
| `vault_token_account` | `AccountInfo` | Vault's token account |
| `user_token_account` | `AccountInfo` | User's USDT account |
| `user` | `Signer` | User wallet |
| `token_program` | `AccountInfo` | SPL Token program |

**Access**: Vault owner only

**State Changes**:
- `total_balance += amount`
- `available_balance += amount`
- `total_deposited += amount`
- `updated_at = now`

**Errors**:
- `ZeroAmount` - Amount is 0
- `Unauthorized` - Caller doesn't own vault

**Emits**: `DepositEvent`

**Example**:
```typescript
await program.methods
  .deposit(new anchor.BN(100_000_000)) // 100 USDT (6 decimals)
  .accountsStrict({
    vault: vaultPda,
    vaultTokenAccount: vaultTokenPda,
    userTokenAccount: userUsdtAccount,
    user: user.publicKey,
    tokenProgram: TOKEN_PROGRAM_ID,
  })
  .signers([user])
  .rpc();
```

---

### 6. withdraw

Withdraws available USDT from vault to user wallet.

```rust
pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()>
```

**Accounts**:
| Account | Type | Description |
|---------|------|-------------|
| `vault` | `Account<CollateralVault>` | User's vault PDA |
| `vault_token_account` | `AccountInfo` | Vault's token account |
| `user_token_account` | `AccountInfo` | User's USDT account |
| `user` | `Signer` | User wallet |
| `token_program` | `AccountInfo` | SPL Token program |

**Access**: Vault owner only

**State Changes**:
- `total_balance -= amount`
- `available_balance -= amount`
- `total_withdrawn += amount`
- `updated_at = now`

**Errors**:
- `ZeroAmount` - Amount is 0
- `InsufficientAvailableBalance` - Not enough unlocked funds
- `Unauthorized` - Caller doesn't own vault

**Emits**: `WithdrawEvent`

**Example**:
```typescript
await program.methods
  .withdraw(new anchor.BN(50_000_000)) // 50 USDT
  .accountsStrict({
    vault: vaultPda,
    vaultTokenAccount: vaultTokenPda,
    userTokenAccount: userUsdtAccount,
    user: user.publicKey,
    tokenProgram: TOKEN_PROGRAM_ID,
  })
  .signers([user])
  .rpc();
```

---

### 7. lock_collateral

Locks collateral for margin positions. Called via CPI by authorized programs.

```rust
pub fn lock_collateral(ctx: Context<LockCollateral>, amount: u64) -> Result<()>
```

**Accounts**:
| Account | Type | Description |
|---------|------|-------------|
| `authority` | `Account<VaultAuthority>` | Vault authority PDA |
| `vault` | `Account<CollateralVault>` | Target user's vault |
| `vault_owner` | `AccountInfo` | Vault owner pubkey |
| `caller` | `Signer` | Admin or authorized program |

**Access**: Admin OR authorized programs

**State Changes**:
- `locked_balance += amount`
- `available_balance -= amount`
- `updated_at = now`

**Errors**:
- `ZeroAmount` - Amount is 0
- `InsufficientAvailableBalance` - Not enough available
- `UnauthorizedProgram` - Caller not authorized
- `VaultPaused` - System is paused

**Emits**: `LockEvent`

**Example (CPI from Position Manager)**:
```rust
// In position manager program
collateral_vault::cpi::lock_collateral(
    CpiContext::new(
        ctx.accounts.vault_program.to_account_info(),
        collateral_vault::cpi::accounts::LockCollateral {
            authority: ctx.accounts.vault_authority.to_account_info(),
            vault: ctx.accounts.user_vault.to_account_info(),
            vault_owner: ctx.accounts.user.to_account_info(),
            caller: ctx.accounts.position_manager_pda.to_account_info(),
        },
    ),
    margin_amount,
)?;
```

---

### 8. unlock_collateral

Unlocks collateral when positions are closed.

```rust
pub fn unlock_collateral(ctx: Context<UnlockCollateral>, amount: u64) -> Result<()>
```

**Accounts**:
| Account | Type | Description |
|---------|------|-------------|
| `authority` | `Account<VaultAuthority>` | Vault authority PDA |
| `vault` | `Account<CollateralVault>` | Target user's vault |
| `vault_owner` | `AccountInfo` | Vault owner pubkey |
| `caller` | `Signer` | Admin or authorized program |

**Access**: Admin OR authorized programs

**State Changes**:
- `locked_balance -= amount`
- `available_balance += amount`
- `updated_at = now`

**Errors**:
- `ZeroAmount` - Amount is 0
- `InsufficientBalance` - Not enough locked
- `UnauthorizedProgram` - Caller not authorized

**Emits**: `UnlockEvent`

---

### 9. transfer_collateral

Transfers collateral between vaults (for liquidations/settlements).

```rust
pub fn transfer_collateral(ctx: Context<TransferCollateral>, amount: u64) -> Result<()>
```

**Accounts**:
| Account | Type | Description |
|---------|------|-------------|
| `authority` | `Account<VaultAuthority>` | Vault authority PDA |
| `from_vault` | `Account<CollateralVault>` | Source vault |
| `from_owner` | `AccountInfo` | Source vault owner |
| `to_vault` | `Account<CollateralVault>` | Destination vault |
| `to_owner` | `AccountInfo` | Destination vault owner |
| `from_token_account` | `AccountInfo` | Source token account |
| `to_token_account` | `AccountInfo` | Destination token account |
| `token_program` | `AccountInfo` | SPL Token program |
| `caller` | `Signer` | Admin or authorized program |

**Access**: Admin OR authorized programs

**State Changes (from_vault)**:
- `locked_balance -= amount`
- `total_balance -= amount`
- `updated_at = now`

**State Changes (to_vault)**:
- `total_balance += amount`
- `available_balance += amount`
- `total_deposited += amount`
- `updated_at = now`

**Errors**:
- `ZeroAmount` - Amount is 0
- `InsufficientBalance` - Not enough locked in source
- `UnauthorizedProgram` - Caller not authorized
- `SameVaultTransfer` - Source equals destination

**Emits**: `TransferEvent`

---

## Events

All events include timestamp for off-chain indexing.

### DepositEvent
```rust
#[event]
pub struct DepositEvent {
    pub user: Pubkey,
    pub vault: Pubkey,
    pub amount: u64,
    pub total_balance: u64,
    pub available_balance: u64,
    pub timestamp: i64,
}
```

### WithdrawEvent
```rust
#[event]
pub struct WithdrawEvent {
    pub user: Pubkey,
    pub vault: Pubkey,
    pub amount: u64,
    pub total_balance: u64,
    pub available_balance: u64,
    pub timestamp: i64,
}
```

### LockEvent
```rust
#[event]
pub struct LockEvent {
    pub vault: Pubkey,
    pub user: Pubkey,
    pub amount: u64,
    pub locked_balance: u64,
    pub available_balance: u64,
    pub locked_by: Pubkey,
    pub timestamp: i64,
}
```

### UnlockEvent
```rust
#[event]
pub struct UnlockEvent {
    pub vault: Pubkey,
    pub user: Pubkey,
    pub amount: u64,
    pub locked_balance: u64,
    pub available_balance: u64,
    pub unlocked_by: Pubkey,
    pub timestamp: i64,
}
```

### TransferEvent
```rust
#[event]
pub struct TransferEvent {
    pub from_vault: Pubkey,
    pub to_vault: Pubkey,
    pub from_user: Pubkey,
    pub to_user: Pubkey,
    pub amount: u64,
    pub initiated_by: Pubkey,
    pub timestamp: i64,
}
```

### ProgramAuthorized / ProgramRevoked
```rust
#[event]
pub struct ProgramAuthorized {
    pub program_id: Pubkey,
    pub authorized_by: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct ProgramRevoked {
    pub program_id: Pubkey,
    pub revoked_by: Pubkey,
    pub timestamp: i64,
}
```

---

## Error Codes

| Code | Name | Description |
|------|------|-------------|
| 6000 | `InsufficientBalance` | Not enough balance for operation |
| 6001 | `InsufficientAvailableBalance` | Not enough unlocked balance |
| 6002 | `ZeroAmount` | Amount must be > 0 |
| 6003 | `Overflow` | Arithmetic overflow |
| 6004 | `Unauthorized` | Caller is not owner/admin |
| 6005 | `UnauthorizedProgram` | Program not in authorized list |
| 6006 | `VaultPaused` | System is paused |
| 6007 | `InvalidMint` | Wrong token mint |
| 6008 | `ProgramAlreadyAuthorized` | Program already in list |
| 6009 | `ProgramNotFound` | Program not in list |
| 6010 | `MaxProgramsReached` | 10 programs limit reached |
| 6011 | `SameVaultTransfer` | Cannot transfer to same vault |

---

## PDA Derivations

### Authority PDA
```typescript
const [authorityPda] = PublicKey.findProgramAddressSync(
  [Buffer.from("authority")],
  programId
);
```

### Vault PDA
```typescript
const [vaultPda] = PublicKey.findProgramAddressSync(
  [Buffer.from("vault"), userPublicKey.toBuffer()],
  programId
);
```

### Vault Token Account PDA
```typescript
const [vaultTokenPda] = PublicKey.findProgramAddressSync(
  [Buffer.from("vault_token"), vaultPda.toBuffer()],
  programId
);
```

---

## Security Model

### Access Control Matrix

| Instruction | User | Admin | Authorized Program |
|-------------|------|-------|-------------------|
| initialize_authority | ✅ (first) | - | - |
| authorize_program | ❌ | ✅ | ❌ |
| revoke_program | ❌ | ✅ | ❌ |
| initialize_vault | ✅ | ✅ | ❌ |
| deposit | ✅ (owner) | ❌ | ❌ |
| withdraw | ✅ (owner) | ❌ | ❌ |
| lock_collateral | ❌ | ✅ | ✅ |
| unlock_collateral | ❌ | ✅ | ✅ |
| transfer_collateral | ❌ | ✅ | ✅ |

### Security Features

1. **PDA-based ownership**: Vaults derived from user pubkey
2. **Isolated token accounts**: Each vault has own token account
3. **Authorized program whitelist**: Only approved programs can lock/unlock
4. **Overflow protection**: All arithmetic uses `checked_*` operations
5. **Balance validation**: Cannot withdraw/transfer more than available
6. **Event logging**: All operations emit events for audit trail

---

## Local Development

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Solana CLI
sh -c "$(curl -sSfL https://release.anza.xyz/stable/install)"

# Install Anchor
cargo install --git https://github.com/coral-xyz/anchor avm --locked
avm install 0.32.1
avm use 0.32.1

# Install Node.js dependencies
yarn install
```

### Build

```bash
# Build the program
anchor build

# Sync program ID
anchor keys sync

# Rebuild with correct ID
anchor build
```

### Deploy (Localnet)

```bash
# Start local validator
solana-test-validator

# In another terminal
anchor deploy
```

### Deploy (Devnet)

```bash
# Configure for devnet
solana config set --url devnet

# Airdrop SOL for deployment
solana airdrop 2

# Deploy
anchor deploy --provider.cluster devnet
```

---

## Testing

### Run All Tests

```bash
anchor test
```

### Test Output Expected

```
collateral-vault
    Authority Management
      ✔ initializes authority
      ✔ authorizes a program
      ✔ fails when non-admin tries to authorize
      ✔ fails to authorize same program twice
    Vault Initialization
      ✔ user1 initializes their vault
      ✔ user2 initializes their vault
    Deposit
      ✔ user1 deposits tokens
      ✔ user2 deposits tokens
      ✔ fails to deposit zero amount
      ✔ allows multiple deposits
    Lock Collateral
      ✔ admin locks user1 collateral
      ✔ authorized program can lock collateral
      ✔ fails when unauthorized tries to lock
      ✔ fails to lock more than available
    Withdraw
      ✔ user1 withdraws unlocked tokens
      ✔ fails to withdraw more than available
      ✔ fails when attacker tries to withdraw
    Unlock Collateral
      ✔ admin unlocks user1 collateral
      ✔ fails when unauthorized tries to unlock
      ✔ fails to unlock more than locked
    Transfer Collateral (Liquidation)
      ✔ admin transfers collateral from user1 to user2
      ✔ fails when unauthorized tries to transfer
      ✔ fails to transfer more than locked
    Revoke Program
      ✔ admin revokes program authorization
      ✔ revoked program can no longer lock
      ✔ fails to revoke non-existent program
    Final State
      ✔ prints final state

  27 passing (11s)
```

### Test Coverage

| Category | Tests | Coverage |
|----------|-------|----------|
| Authority Management | 4 | ✅ |
| Vault Initialization | 2 | ✅ |
| Deposit | 4 | ✅ |
| Lock Collateral | 4 | ✅ |
| Withdraw | 3 | ✅ |
| Unlock Collateral | 3 | ✅ |
| Transfer Collateral | 3 | ✅ |
| Revoke Program | 3 | ✅ |
| Final State | 1 | ✅ |
| **Total** | **27** | ✅ |

---

## Backend Integration

> 🚧 **Work In Progress**

### Planned Components

| Component | Technology | Status |
|-----------|------------|--------|
| REST API | Actix-web | 🚧 WIP |
| Database | PostgreSQL + SQLx | 🚧 WIP |
| WebSocket | actix-web-actors | 🚧 WIP |
| Event Indexer | Solana RPC | 🚧 WIP |
| Docker | docker-compose | 🚧 WIP |

### API Endpoints (Planned)

```
POST   /vault/initialize     - Create new vault
POST   /vault/deposit        - Deposit collateral
POST   /vault/withdraw       - Withdraw collateral
GET    /vault/balance/:user  - Get vault balance
GET    /vault/transactions   - Transaction history
GET    /vault/tvl            - Total value locked
WS     /ws/balances          - Real-time balance updates
```

### Database Schema (Planned)

```sql
-- Vault accounts
CREATE TABLE vaults (
    id SERIAL PRIMARY KEY,
    owner VARCHAR(44) UNIQUE NOT NULL,
    vault_address VARCHAR(44) NOT NULL,
    token_account VARCHAR(44) NOT NULL,
    total_balance BIGINT DEFAULT 0,
    locked_balance BIGINT DEFAULT 0,
    available_balance BIGINT DEFAULT 0,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);

-- Transaction history
CREATE TABLE transactions (
    id SERIAL PRIMARY KEY,
    vault_id INTEGER REFERENCES vaults(id),
    tx_type VARCHAR(20) NOT NULL,
    amount BIGINT NOT NULL,
    signature VARCHAR(88) NOT NULL,
    timestamp TIMESTAMP DEFAULT NOW()
);
```

---

## File Structure

```
programs/collateral-vault/src/
├── lib.rs                              # Program entry (9 instructions)
├── state.rs                            # Account structures
├── errors.rs                           # Error codes
├── events.rs                           # Event definitions
└── instructions/
    ├── mod.rs                          # Module exports
    ├── initialize_authority.rs         # Admin setup
    ├── authorize_program.rs            # Whitelist program
    ├── revoke_program.rs               # Remove program
    ├── initialize_vault.rs             # Create user vault
    ├── deposit.rs                      # User deposit
    ├── withdraw.rs                     # User withdraw
    ├── lock_collateral.rs              # Lock for margin
    ├── unlock_collateral.rs            # Unlock margin
    └── transfer_collateral.rs          # Liquidation transfer
```

---

## License

Confidential - GoQuant Assignment

---

*Last Updated: January 10, 2025*