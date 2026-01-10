pub mod models;
pub mod queries;

use sqlx::postgres::PgPoolOptions;
use sqlx::{Pool, Postgres};
use std::time::Duration;

#[derive(Clone)]
pub struct Database {
    pub pool: Pool<Postgres>,
}

impl Database {
    pub async fn new(database_url: &str) -> Result<Self, sqlx::Error> {
        let pool = PgPoolOptions::new()
            .max_connections(10)
            .acquire_timeout(Duration::from_secs(30))
            .connect(database_url)
            .await?;
        Ok(Self { pool })
    }

    pub async fn run_migrations(&self) -> Result<(), sqlx::Error> {
        // Tables created by Docker init script
        // This ensures they exist if running without Docker
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS vaults (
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
            )"
        ).execute(&self.pool).await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS transactions (
                id SERIAL PRIMARY KEY,
                vault_id INTEGER REFERENCES vaults(id),
                tx_type VARCHAR(20) NOT NULL,
                amount BIGINT NOT NULL,
                signature VARCHAR(88) NOT NULL,
                status VARCHAR(20) DEFAULT 'confirmed',
                created_at TIMESTAMPTZ DEFAULT NOW()
            )"
        ).execute(&self.pool).await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS balance_snapshots (
                id SERIAL PRIMARY KEY,
                vault_id INTEGER REFERENCES vaults(id),
                total_balance BIGINT NOT NULL,
                locked_balance BIGINT NOT NULL,
                available_balance BIGINT NOT NULL,
                snapshot_type VARCHAR(10) NOT NULL,
                created_at TIMESTAMPTZ DEFAULT NOW()
            )"
        ).execute(&self.pool).await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS reconciliation_logs (
                id SERIAL PRIMARY KEY,
                vault_id INTEGER REFERENCES vaults(id),
                onchain_balance BIGINT NOT NULL,
                offchain_balance BIGINT NOT NULL,
                difference BIGINT NOT NULL,
                status VARCHAR(20) NOT NULL,
                resolved_at TIMESTAMPTZ,
                created_at TIMESTAMPTZ DEFAULT NOW()
            )"
        ).execute(&self.pool).await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS audit_logs (
                id SERIAL PRIMARY KEY,
                vault_id INTEGER,
                action VARCHAR(50) NOT NULL,
                actor VARCHAR(44),
                details JSONB,
                ip_address VARCHAR(45),
                created_at TIMESTAMPTZ DEFAULT NOW()
            )"
        ).execute(&self.pool).await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS config (
                id SERIAL PRIMARY KEY,
                key VARCHAR(100) UNIQUE NOT NULL,
                value TEXT NOT NULL
            )"
        ).execute(&self.pool).await?;

        Ok(())
    }
}
