use crate::db::Database;
use crate::db::queries;
use crate::solana::SolanaClient;
use log::{info, warn, error};
use tokio::sync::broadcast;
use tokio::time::{interval, Duration};
use serde_json::json;

/// Vault Monitor - Continuously monitor all vaults
/// - Detect unauthorized access attempts
/// - Alert on unusual activity
/// - Track total value locked (TVL)
/// - Generate analytics
pub struct VaultMonitor {
    db: Database,
    solana: SolanaClient,
    ws_sender: broadcast::Sender<String>,
}

impl VaultMonitor {
    pub fn new(db: Database, solana: SolanaClient, ws_sender: broadcast::Sender<String>) -> Self {
        info!("VaultMonitor initialized");
        Self { db, solana, ws_sender }
    }

    /// Start monitoring loop
    pub async fn start(&self) {
        let mut snapshot_interval = interval(Duration::from_secs(3600)); // Hourly
        let mut reconcile_interval = interval(Duration::from_secs(300)); // Every 5 minutes
        let mut tvl_interval = interval(Duration::from_secs(60)); // Every minute

        loop {
            tokio::select! {
                _ = snapshot_interval.tick() => {
                    self.take_snapshots().await;
                }
                _ = reconcile_interval.tick() => {
                    self.reconcile_balances().await;
                }
                _ = tvl_interval.tick() => {
                    self.broadcast_tvl().await;
                }
            }
        }
    }

    /// Take hourly balance snapshots
    async fn take_snapshots(&self) {
        info!("Taking balance snapshots...");
        if let Ok(vaults) = queries::get_all_vaults(&self.db.pool).await {
            for vault in vaults {
                let _ = queries::create_balance_snapshot(
                    &self.db.pool,
                    vault.id,
                    vault.total_balance,
                    vault.locked_balance,
                    vault.available_balance,
                    "hourly",
                ).await;
            }
        }
    }

    /// Reconcile on-chain vs off-chain balances
    async fn reconcile_balances(&self) {
        if let Ok(vaults) = queries::get_all_vaults(&self.db.pool).await {
            for vault in vaults {
                match self.solana.fetch_vault_balance(&vault.owner).await {
                    Ok(onchain) => {
                        let offchain = vault.total_balance as u64;
                        if onchain.total_balance != offchain {
                            warn!(
                                "Balance discrepancy for vault {}: onchain={}, offchain={}",
                                vault.id, onchain.total_balance, offchain
                            );
                            let _ = queries::create_reconciliation_log(
                                &self.db.pool,
                                vault.id,
                                onchain.total_balance as i64,
                                offchain as i64,
                            ).await;
                        }
                    }
                    Err(e) => {
                        // Vault might not exist on-chain yet
                        if !e.to_string().contains("AccountNotFound") {
                            error!("Failed to fetch vault balance: {}", e);
                        }
                    }
                }
            }
        }
    }

    /// Broadcast TVL updates via WebSocket
    async fn broadcast_tvl(&self) {
        if let Ok(tvl) = queries::get_tvl(&self.db.pool).await {
            if let Ok(vaults) = queries::get_all_vaults(&self.db.pool).await {
                let msg = json!({
                    "type": "tvl_update",
                    "data": {
                        "total_tvl": tvl,
                        "vault_count": vaults.len()
                    }
                }).to_string();
                let _ = self.ws_sender.send(msg);
            }
        }
    }
}
