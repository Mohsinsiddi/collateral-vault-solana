use anchor_lang::prelude::*;
use crate::state::CollateralVault;
use crate::errors::VaultError;
use crate::events::WithdrawEvent;

fn spl_token_program_id() -> Pubkey {
    Pubkey::try_from("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA").unwrap()
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        seeds = [b"vault", user.key().as_ref()],
        bump = vault.bump,
        constraint = vault.owner == user.key() @ VaultError::Unauthorized
    )]
    pub vault: Account<'info, CollateralVault>,

    /// CHECK: Vault's token account
    #[account(mut, address = vault.token_account)]
    pub vault_token_account: AccountInfo<'info>,

    /// CHECK: User's token account
    #[account(mut)]
    pub user_token_account: AccountInfo<'info>,

    #[account(mut)]
    pub user: Signer<'info>,

    /// CHECK: SPL Token program
    #[account(address = spl_token_program_id())]
    pub token_program: AccountInfo<'info>,
}

pub fn handler(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    require!(amount > 0, VaultError::ZeroAmount);

    let vault = &mut ctx.accounts.vault;
    require!(vault.available_balance >= amount, VaultError::InsufficientAvailableBalance);

    let clock = Clock::get()?;

    // Vault PDA signs the transfer
    let user_key = vault.owner;
    let vault_bump = vault.bump;
    let signer_seeds: &[&[&[u8]]] = &[&[b"vault", user_key.as_ref(), &[vault_bump]]];

    // Transfer tokens: vault -> user (Transfer = instruction 3)
    let mut data = vec![3u8];
    data.extend_from_slice(&amount.to_le_bytes());

    let transfer_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: ctx.accounts.token_program.key(),
        accounts: vec![
            anchor_lang::solana_program::instruction::AccountMeta::new(
                ctx.accounts.vault_token_account.key(),
                false,
            ),
            anchor_lang::solana_program::instruction::AccountMeta::new(
                ctx.accounts.user_token_account.key(),
                false,
            ),
            anchor_lang::solana_program::instruction::AccountMeta::new_readonly(
                vault.key(),
                true,
            ),
        ],
        data,
    };

    anchor_lang::solana_program::program::invoke_signed(
        &transfer_ix,
        &[
            ctx.accounts.vault_token_account.to_account_info(),
            ctx.accounts.user_token_account.to_account_info(),
            vault.to_account_info(),
        ],
        signer_seeds,
    )?;

    // Update vault state
    vault.total_balance = vault.total_balance.checked_sub(amount).ok_or(VaultError::Overflow)?;
    vault.available_balance = vault.available_balance.checked_sub(amount).ok_or(VaultError::Overflow)?;
    vault.total_withdrawn = vault.total_withdrawn.checked_add(amount).ok_or(VaultError::Overflow)?;
    vault.updated_at = clock.unix_timestamp;

    // Emit event
    emit!(WithdrawEvent {
        user: vault.owner,
        vault: vault.key(),
        amount,
        total_balance: vault.total_balance,
        available_balance: vault.available_balance,
        timestamp: clock.unix_timestamp,
    });

    msg!("Withdrew {} tokens. Balance: {}", amount, vault.total_balance);
    Ok(())
}