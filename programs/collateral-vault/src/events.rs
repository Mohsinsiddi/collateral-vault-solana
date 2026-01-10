use anchor_lang::prelude::*;

#[event]
pub struct VaultInitialized {
    pub user: Pubkey,
    pub vault: Pubkey,
    pub token_account: Pubkey,
    pub token_mint: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct DepositEvent {
    pub user: Pubkey,
    pub vault: Pubkey,
    pub amount: u64,
    pub total_balance: u64,
    pub available_balance: u64,
    pub timestamp: i64,
}

#[event]
pub struct WithdrawEvent {
    pub user: Pubkey,
    pub vault: Pubkey,
    pub amount: u64,
    pub total_balance: u64,
    pub available_balance: u64,
    pub timestamp: i64,
}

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