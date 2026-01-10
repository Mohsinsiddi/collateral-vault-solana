use anchor_lang::prelude::*;

/// Maximum number of authorized programs that can call lock/unlock/transfer
pub const MAX_AUTHORIZED_PROGRAMS: usize = 10;

/// Global authority that controls the vault system
/// Seeds: [b"authority"]
#[account]
pub struct VaultAuthority {
    /// Admin who can authorize/revoke programs
    pub admin: Pubkey,
    /// List of program IDs authorized to call lock/unlock/transfer
    pub authorized_programs: Vec<Pubkey>,
    /// Bump seed for PDA
    pub bump: u8,
    /// Whether the system is paused
    pub paused: bool,
    /// Total number of vaults created
    pub total_vaults: u64,
}

impl VaultAuthority {
    /// Space calculation
    pub const LEN: usize = 8 +                              // discriminator
        32 +                                                 // admin
        4 + (32 * MAX_AUTHORIZED_PROGRAMS) +                // authorized_programs vec
        1 +                                                  // bump
        1 +                                                  // paused
        8;                                                   // total_vaults

    /// Check if a program is authorized
    pub fn is_authorized(&self, program_id: &Pubkey) -> bool {
        self.authorized_programs.contains(program_id)
    }
}

/// Collateral Vault - Per-user isolated vault
/// Seeds: [b"vault", user.key().as_ref()]
#[account]
#[derive(InitSpace)]
pub struct CollateralVault {
    /// Owner of the vault (user's wallet)
    pub owner: Pubkey,
    /// Associated token account holding the collateral
    pub token_account: Pubkey,
    /// Token mint address (USDT)
    pub token_mint: Pubkey,
    /// Total balance in the vault (locked + available)
    pub total_balance: u64,
    /// Balance locked for margin/positions
    pub locked_balance: u64,
    /// Available balance (total - locked)
    pub available_balance: u64,
    /// Cumulative amount deposited (lifetime)
    pub total_deposited: u64,
    /// Cumulative amount withdrawn (lifetime)
    pub total_withdrawn: u64,
    /// Timestamp when vault was created
    pub created_at: i64,
    /// Timestamp of last update
    pub updated_at: i64,
    /// Bump seed for vault PDA
    pub bump: u8,
    /// Bump seed for token account PDA
    pub token_account_bump: u8,
}

impl CollateralVault {
    /// Check if user has sufficient available balance
    pub fn has_available_balance(&self, amount: u64) -> bool {
        self.available_balance >= amount
    }

    /// Check if user has sufficient locked balance
    pub fn has_locked_balance(&self, amount: u64) -> bool {
        self.locked_balance >= amount
    }
}