use log::info;

/// Balance Tracker - Monitor vault balances in real-time
/// - Calculate available balance
/// - Alert on low balances
/// - Reconcile on-chain vs off-chain state
/// - Detect discrepancies
pub struct BalanceTracker {
    low_balance_threshold: u64,
}

impl BalanceTracker {
    pub fn new() -> Self {
        info!("BalanceTracker initialized");
        Self {
            low_balance_threshold: 10_000_000, // 10 USDT
        }
    }

    /// Check if balance is low
    pub fn is_low_balance(&self, available: u64) -> bool {
        available < self.low_balance_threshold
    }

    /// Calculate available balance
    pub fn calculate_available(&self, total: u64, locked: u64) -> u64 {
        total.saturating_sub(locked)
    }

    /// Check for discrepancy between on-chain and off-chain
    pub fn check_discrepancy(&self, onchain: u64, offchain: u64) -> Option<i64> {
        let diff = onchain as i64 - offchain as i64;
        if diff != 0 {
            Some(diff)
        } else {
            None
        }
    }
}
