use anchor_lang::prelude::*;
use crate::state::{VaultAuthority, CollateralVault};
use crate::errors::VaultError;
use crate::events::TransferEvent;

fn spl_token_program_id() -> Pubkey {
    Pubkey::try_from("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA").unwrap()
}

#[derive(Accounts)]
pub struct TransferCollateral<'info> {
    #[account(
        seeds = [b"authority"],
        bump = authority.bump
    )]
    pub authority: Account<'info, VaultAuthority>,

    #[account(
        mut,
        seeds = [b"vault", from_owner.key().as_ref()],
        bump = from_vault.bump
    )]
    pub from_vault: Account<'info, CollateralVault>,

    /// CHECK: Source vault owner
    pub from_owner: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [b"vault", to_owner.key().as_ref()],
        bump = to_vault.bump
    )]
    pub to_vault: Account<'info, CollateralVault>,

    /// CHECK: Destination vault owner
    pub to_owner: AccountInfo<'info>,

    /// CHECK: From vault's token account
    #[account(mut, address = from_vault.token_account)]
    pub from_token_account: AccountInfo<'info>,

    /// CHECK: To vault's token account
    #[account(mut, address = to_vault.token_account)]
    pub to_token_account: AccountInfo<'info>,

    /// CHECK: SPL Token program
    #[account(address = spl_token_program_id())]
    pub token_program: AccountInfo<'info>,

    /// Caller must be admin OR in authorized_programs
    pub caller: Signer<'info>,
}

pub fn handler(ctx: Context<TransferCollateral>, amount: u64) -> Result<()> {
    require!(amount > 0, VaultError::ZeroAmount);
    require!(
        ctx.accounts.from_vault.key() != ctx.accounts.to_vault.key(),
        VaultError::SameVaultTransfer
    );

    let authority = &ctx.accounts.authority;
    let caller_key = ctx.accounts.caller.key();

    // Check authorization: admin OR in authorized_programs list
    let is_admin = authority.admin == caller_key;
    let is_authorized = authority.is_authorized(&caller_key);
    require!(is_admin || is_authorized, VaultError::UnauthorizedProgram);

    let from_vault = &mut ctx.accounts.from_vault;
    let to_vault = &mut ctx.accounts.to_vault;

    // Transfer from locked collateral (liquidation)
    require!(from_vault.locked_balance >= amount, VaultError::InsufficientBalance);

    let clock = Clock::get()?;

    // Actual token transfer: from_vault -> to_vault
    let from_owner_key = from_vault.owner;
    let from_bump = from_vault.bump;
    let signer_seeds: &[&[&[u8]]] = &[&[b"vault", from_owner_key.as_ref(), &[from_bump]]];

    let mut data = vec![3u8];
    data.extend_from_slice(&amount.to_le_bytes());

    let transfer_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: ctx.accounts.token_program.key(),
        accounts: vec![
            anchor_lang::solana_program::instruction::AccountMeta::new(
                ctx.accounts.from_token_account.key(),
                false,
            ),
            anchor_lang::solana_program::instruction::AccountMeta::new(
                ctx.accounts.to_token_account.key(),
                false,
            ),
            anchor_lang::solana_program::instruction::AccountMeta::new_readonly(
                from_vault.key(),
                true,
            ),
        ],
        data,
    };

    anchor_lang::solana_program::program::invoke_signed(
        &transfer_ix,
        &[
            ctx.accounts.from_token_account.to_account_info(),
            ctx.accounts.to_token_account.to_account_info(),
            from_vault.to_account_info(),
        ],
        signer_seeds,
    )?;

    // Update from_vault state
    from_vault.locked_balance = from_vault.locked_balance.checked_sub(amount).ok_or(VaultError::Overflow)?;
    from_vault.total_balance = from_vault.total_balance.checked_sub(amount).ok_or(VaultError::Overflow)?;
    from_vault.updated_at = clock.unix_timestamp;

    // Update to_vault state (deposited as available)
    to_vault.total_balance = to_vault.total_balance.checked_add(amount).ok_or(VaultError::Overflow)?;
    to_vault.available_balance = to_vault.available_balance.checked_add(amount).ok_or(VaultError::Overflow)?;
    to_vault.total_deposited = to_vault.total_deposited.checked_add(amount).ok_or(VaultError::Overflow)?;
    to_vault.updated_at = clock.unix_timestamp;

    // Emit event
    emit!(TransferEvent {
        from_vault: from_vault.key(),
        to_vault: to_vault.key(),
        from_user: from_vault.owner,
        to_user: to_vault.owner,
        amount,
        initiated_by: caller_key,
        timestamp: clock.unix_timestamp,
    });

    msg!(
        "Transferred {} tokens from {} to {} (liquidation)",
        amount,
        from_vault.owner,
        to_vault.owner
    );
    Ok(())
}