use anchor_lang::prelude::*;

declare_id!("DGsWtk49ywqAJ8tzib4DiFtBPc9tBqdR2RDcyB5vZFAA");

pub mod errors;
pub mod events;
pub mod state;
pub mod instructions;

use instructions::*;

#[program]
pub mod collateral_vault {
    use super::*;

    /// Initialize the global vault authority (admin only, once)
    pub fn initialize_authority(ctx: Context<InitializeAuthority>) -> Result<()> {
        instructions::initialize_authority::handler(ctx)
    }

    /// Authorize a program to call lock/unlock/transfer (admin only)
    pub fn authorize_program(ctx: Context<AuthorizeProgram>, program_id: Pubkey) -> Result<()> {
        instructions::authorize_program::handler(ctx, program_id)
    }

    /// Revoke program authorization (admin only)
    pub fn revoke_program(ctx: Context<RevokeProgram>, program_id: Pubkey) -> Result<()> {
        instructions::revoke_program::handler(ctx, program_id)
    }

    /// Initialize a new collateral vault for a user
    pub fn initialize_vault(ctx: Context<InitializeVault>) -> Result<()> {
        instructions::initialize_vault::handler(ctx)
    }

    /// Deposit collateral into the vault
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        instructions::deposit::handler(ctx, amount)
    }

    /// Withdraw collateral from the vault
    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        instructions::withdraw::handler(ctx, amount)
    }

    /// Lock collateral for margin position (authorized programs only)
    pub fn lock_collateral(ctx: Context<LockCollateral>, amount: u64) -> Result<()> {
        instructions::lock_collateral::handler(ctx, amount)
    }

    /// Unlock collateral from margin position (authorized programs only)
    pub fn unlock_collateral(ctx: Context<UnlockCollateral>, amount: u64) -> Result<()> {
        instructions::unlock_collateral::handler(ctx, amount)
    }

    /// Transfer collateral between vaults for liquidations (authorized programs only)
    pub fn transfer_collateral(ctx: Context<TransferCollateral>, amount: u64) -> Result<()> {
        instructions::transfer_collateral::handler(ctx, amount)
    }
}