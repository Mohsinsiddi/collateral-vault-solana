-- Vault accounts table
CREATE TABLE IF NOT EXISTS vaults (
    id SERIAL PRIMARY KEY,
    owner VARCHAR(44) UNIQUE NOT NULL,
    vault_address VARCHAR(44) NOT NULL,
    token_account VARCHAR(44) NOT NULL,
    total_balance BIGINT DEFAULT 0,
    locked_balance BIGINT DEFAULT 0,
    available_balance BIGINT DEFAULT 0,
    total_deposited BIGINT DEFAULT 0,
    total_withdrawn BIGINT DEFAULT 0,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Transaction history table
CREATE TABLE IF NOT EXISTS transactions (
    id SERIAL PRIMARY KEY,
    vault_id INTEGER REFERENCES vaults(id),
    tx_type VARCHAR(20) NOT NULL,
    amount BIGINT NOT NULL,
    signature VARCHAR(88) NOT NULL,
    status VARCHAR(20) DEFAULT 'confirmed',
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Balance snapshots (hourly/daily)
CREATE TABLE IF NOT EXISTS balance_snapshots (
    id SERIAL PRIMARY KEY,
    vault_id INTEGER REFERENCES vaults(id),
    total_balance BIGINT NOT NULL,
    locked_balance BIGINT NOT NULL,
    available_balance BIGINT NOT NULL,
    snapshot_type VARCHAR(10) NOT NULL, -- 'hourly' or 'daily'
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Reconciliation logs
CREATE TABLE IF NOT EXISTS reconciliation_logs (
    id SERIAL PRIMARY KEY,
    vault_id INTEGER REFERENCES vaults(id),
    onchain_balance BIGINT NOT NULL,
    offchain_balance BIGINT NOT NULL,
    difference BIGINT NOT NULL,
    status VARCHAR(20) NOT NULL, -- 'matched', 'discrepancy'
    resolved_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Audit trail
CREATE TABLE IF NOT EXISTS audit_logs (
    id SERIAL PRIMARY KEY,
    vault_id INTEGER,
    action VARCHAR(50) NOT NULL,
    actor VARCHAR(44),
    details JSONB,
    ip_address VARCHAR(45),
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Config table
CREATE TABLE IF NOT EXISTS config (
    id SERIAL PRIMARY KEY,
    key VARCHAR(100) UNIQUE NOT NULL,
    value TEXT NOT NULL
);

-- Indexes
CREATE INDEX IF NOT EXISTS idx_vaults_owner ON vaults(owner);
CREATE INDEX IF NOT EXISTS idx_tx_vault ON transactions(vault_id);
CREATE INDEX IF NOT EXISTS idx_tx_created ON transactions(created_at);
CREATE INDEX IF NOT EXISTS idx_snapshots_vault ON balance_snapshots(vault_id);
CREATE INDEX IF NOT EXISTS idx_snapshots_created ON balance_snapshots(created_at);
CREATE INDEX IF NOT EXISTS idx_recon_vault ON reconciliation_logs(vault_id);
CREATE INDEX IF NOT EXISTS idx_audit_vault ON audit_logs(vault_id);
CREATE INDEX IF NOT EXISTS idx_audit_created ON audit_logs(created_at);
