use super::models::*;
use sqlx::{Pool, Postgres};
use serde_json::json;

// ========== Vault Queries ==========

pub async fn get_vault_by_owner(pool: &Pool<Postgres>, owner: &str) -> Result<Option<Vault>, sqlx::Error> {
    sqlx::query_as::<_, Vault>("SELECT * FROM vaults WHERE owner = $1")
        .bind(owner)
        .fetch_optional(pool)
        .await
}

pub async fn create_vault(pool: &Pool<Postgres>, owner: &str, vault_address: &str, token_account: &str) -> Result<Vault, sqlx::Error> {
    sqlx::query_as::<_, Vault>(
        "INSERT INTO vaults (owner, vault_address, token_account) VALUES ($1, $2, $3) RETURNING *"
    )
    .bind(owner).bind(vault_address).bind(token_account)
    .fetch_one(pool).await
}

pub async fn update_vault_balance(
    pool: &Pool<Postgres>,
    id: i32,
    total: i64,
    locked: i64,
    available: i64,
) -> Result<Vault, sqlx::Error> {
    sqlx::query_as::<_, Vault>(
        "UPDATE vaults SET total_balance=$2, locked_balance=$3, available_balance=$4, updated_at=NOW() WHERE id=$1 RETURNING *"
    )
    .bind(id).bind(total).bind(locked).bind(available)
    .fetch_one(pool).await
}

pub async fn update_vault_deposited(pool: &Pool<Postgres>, id: i32, amount: i64) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE vaults SET total_deposited = total_deposited + $2 WHERE id = $1")
        .bind(id).bind(amount).execute(pool).await?;
    Ok(())
}

pub async fn update_vault_withdrawn(pool: &Pool<Postgres>, id: i32, amount: i64) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE vaults SET total_withdrawn = total_withdrawn + $2 WHERE id = $1")
        .bind(id).bind(amount).execute(pool).await?;
    Ok(())
}

pub async fn get_all_vaults(pool: &Pool<Postgres>) -> Result<Vec<Vault>, sqlx::Error> {
    sqlx::query_as::<_, Vault>("SELECT * FROM vaults ORDER BY created_at DESC")
        .fetch_all(pool).await
}

pub async fn get_tvl(pool: &Pool<Postgres>) -> Result<i64, sqlx::Error> {
    let result: (i64,) = sqlx::query_as("SELECT COALESCE(SUM(total_balance), 0)::BIGINT FROM vaults")
        .fetch_one(pool).await?;
    Ok(result.0)
}

// ========== Transaction Queries ==========

pub async fn create_transaction(
    pool: &Pool<Postgres>,
    vault_id: i32,
    tx_type: &str,
    amount: i64,
    signature: &str,
) -> Result<Transaction, sqlx::Error> {
    sqlx::query_as::<_, Transaction>(
        "INSERT INTO transactions (vault_id, tx_type, amount, signature) VALUES ($1, $2, $3, $4) RETURNING *"
    )
    .bind(vault_id).bind(tx_type).bind(amount).bind(signature)
    .fetch_one(pool).await
}

pub async fn get_transactions(pool: &Pool<Postgres>, vault_id: i32) -> Result<Vec<Transaction>, sqlx::Error> {
    sqlx::query_as::<_, Transaction>(
        "SELECT * FROM transactions WHERE vault_id = $1 ORDER BY created_at DESC LIMIT 100"
    )
    .bind(vault_id).fetch_all(pool).await
}

pub async fn get_transactions_by_type(
    pool: &Pool<Postgres>,
    vault_id: i32,
    tx_type: &str,
) -> Result<Vec<Transaction>, sqlx::Error> {
    sqlx::query_as::<_, Transaction>(
        "SELECT * FROM transactions WHERE vault_id = $1 AND tx_type = $2 ORDER BY created_at DESC"
    )
    .bind(vault_id).bind(tx_type).fetch_all(pool).await
}

// ========== Balance Snapshot Queries ==========

pub async fn create_balance_snapshot(
    pool: &Pool<Postgres>,
    vault_id: i32,
    total: i64,
    locked: i64,
    available: i64,
    snapshot_type: &str,
) -> Result<BalanceSnapshot, sqlx::Error> {
    sqlx::query_as::<_, BalanceSnapshot>(
        "INSERT INTO balance_snapshots (vault_id, total_balance, locked_balance, available_balance, snapshot_type) 
         VALUES ($1, $2, $3, $4, $5) RETURNING *"
    )
    .bind(vault_id).bind(total).bind(locked).bind(available).bind(snapshot_type)
    .fetch_one(pool).await
}

pub async fn get_balance_snapshots(
    pool: &Pool<Postgres>,
    vault_id: i32,
    snapshot_type: &str,
    limit: i32,
) -> Result<Vec<BalanceSnapshot>, sqlx::Error> {
    sqlx::query_as::<_, BalanceSnapshot>(
        "SELECT * FROM balance_snapshots WHERE vault_id = $1 AND snapshot_type = $2 
         ORDER BY created_at DESC LIMIT $3"
    )
    .bind(vault_id).bind(snapshot_type).bind(limit)
    .fetch_all(pool).await
}

// ========== Reconciliation Queries ==========

pub async fn create_reconciliation_log(
    pool: &Pool<Postgres>,
    vault_id: i32,
    onchain: i64,
    offchain: i64,
) -> Result<ReconciliationLog, sqlx::Error> {
    let difference = onchain - offchain;
    let status = if difference == 0 { "matched" } else { "discrepancy" };
    
    sqlx::query_as::<_, ReconciliationLog>(
        "INSERT INTO reconciliation_logs (vault_id, onchain_balance, offchain_balance, difference, status) 
         VALUES ($1, $2, $3, $4, $5) RETURNING *"
    )
    .bind(vault_id).bind(onchain).bind(offchain).bind(difference).bind(status)
    .fetch_one(pool).await
}

pub async fn get_discrepancies(pool: &Pool<Postgres>) -> Result<Vec<ReconciliationLog>, sqlx::Error> {
    sqlx::query_as::<_, ReconciliationLog>(
        "SELECT * FROM reconciliation_logs WHERE status = 'discrepancy' AND resolved_at IS NULL ORDER BY created_at DESC"
    )
    .fetch_all(pool).await
}

// ========== Audit Log Queries ==========

pub async fn create_audit_log(
    pool: &Pool<Postgres>,
    vault_id: Option<i32>,
    action: &str,
    actor: Option<&str>,
    details: Option<serde_json::Value>,
    ip_address: Option<&str>,
) -> Result<AuditLog, sqlx::Error> {
    sqlx::query_as::<_, AuditLog>(
        "INSERT INTO audit_logs (vault_id, action, actor, details, ip_address) 
         VALUES ($1, $2, $3, $4, $5) RETURNING *"
    )
    .bind(vault_id).bind(action).bind(actor).bind(details).bind(ip_address)
    .fetch_one(pool).await
}

pub async fn get_audit_logs(pool: &Pool<Postgres>, vault_id: i32, limit: i32) -> Result<Vec<AuditLog>, sqlx::Error> {
    sqlx::query_as::<_, AuditLog>(
        "SELECT * FROM audit_logs WHERE vault_id = $1 ORDER BY created_at DESC LIMIT $2"
    )
    .bind(vault_id).bind(limit)
    .fetch_all(pool).await
}

// ========== Config Queries ==========

pub async fn get_config(pool: &Pool<Postgres>, key: &str) -> Result<Option<ConfigRow>, sqlx::Error> {
    sqlx::query_as::<_, ConfigRow>("SELECT * FROM config WHERE key = $1")
        .bind(key).fetch_optional(pool).await
}

pub async fn set_config(pool: &Pool<Postgres>, key: &str, value: &str) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO config (key, value) VALUES ($1, $2) ON CONFLICT (key) DO UPDATE SET value = $2")
        .bind(key).bind(value).execute(pool).await?;
    Ok(())
}
