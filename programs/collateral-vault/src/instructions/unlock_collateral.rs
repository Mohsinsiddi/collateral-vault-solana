use anchor_lang::prelude::*;
use crate::state::{VaultAuthority, CollateralVault};
use crate::errors::VaultError;
use crate::events::UnlockEvent;

#[derive(Accounts)]
pub struct UnlockCollateral<'info> {
    #[account(
        seeds = [b"authority"],
        bump = authority.bump
    )]
    pub authority: Account<'info, VaultAuthority>,

    #[account(
        mut,
        seeds = [b"vault", vault_owner.key().as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, CollateralVault>,

    /// CHECK: The owner of the vault
    pub vault_owner: AccountInfo<'info>,

    /// Caller must be admin OR in authorized_programs
    pub caller: Signer<'info>,
}

pub fn handler(ctx: Context<UnlockCollateral>, amount: u64) -> Result<()> {
    require!(amount > 0, VaultError::ZeroAmount);

    let authority = &ctx.accounts.authority;
    let caller_key = ctx.accounts.caller.key();

    // Check authorization: admin OR in authorized_programs list
    let is_admin = authority.admin == caller_key;
    let is_authorized = authority.is_authorized(&caller_key);
    require!(is_admin || is_authorized, VaultError::UnauthorizedProgram);

    let vault = &mut ctx.accounts.vault;
    require!(vault.locked_balance >= amount, VaultError::InsufficientBalance);

    let clock = Clock::get()?;

    // Unlock the collateral
    vault.locked_balance = vault.locked_balance.checked_sub(amount).ok_or(VaultError::Overflow)?;
    vault.available_balance = vault.available_balance.checked_add(amount).ok_or(VaultError::Overflow)?;
    vault.updated_at = clock.unix_timestamp;

    // Emit event
    emit!(UnlockEvent {
        vault: vault.key(),
        user: vault.owner,
        amount,
        locked_balance: vault.locked_balance,
        available_balance: vault.available_balance,
        unlocked_by: caller_key,
        timestamp: clock.unix_timestamp,
    });

    msg!(
        "Unlocked {} tokens. Locked: {}, Available: {}",
        amount,
        vault.locked_balance,
        vault.available_balance
    );
    Ok(())
}