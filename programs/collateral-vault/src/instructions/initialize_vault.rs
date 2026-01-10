use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::state::{VaultAuthority, CollateralVault};
use crate::errors::VaultError;
use crate::events::VaultInitialized;

fn spl_token_program_id() -> Pubkey {
    Pubkey::try_from("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA").unwrap()
}

#[derive(Accounts)]
pub struct InitializeVault<'info> {
    #[account(
        mut,
        seeds = [b"authority"],
        bump = authority.bump
    )]
    pub authority: Account<'info, VaultAuthority>,

    #[account(
        init,
        payer = user,
        space = 8 + CollateralVault::INIT_SPACE,
        seeds = [b"vault", user.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, CollateralVault>,

    /// CHECK: The mint account for the token (USDT)
    pub mint: AccountInfo<'info>,

    /// CHECK: User's vault token account - will be initialized via CPI
    #[account(
        mut,
        seeds = [b"vault_token", vault.key().as_ref()],
        bump
    )]
    pub vault_token_account: AccountInfo<'info>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub system_program: Program<'info, System>,

    /// CHECK: SPL Token program
    #[account(address = spl_token_program_id())]
    pub token_program: AccountInfo<'info>,

    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(ctx: Context<InitializeVault>) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    let authority = &mut ctx.accounts.authority;
    let clock = Clock::get()?;

    // Initialize vault state
    vault.owner = ctx.accounts.user.key();
    vault.token_account = ctx.accounts.vault_token_account.key();
    vault.token_mint = ctx.accounts.mint.key();
    vault.total_balance = 0;
    vault.locked_balance = 0;
    vault.available_balance = 0;
    vault.total_deposited = 0;
    vault.total_withdrawn = 0;
    vault.created_at = clock.unix_timestamp;
    vault.updated_at = clock.unix_timestamp;
    vault.bump = ctx.bumps.vault;
    vault.token_account_bump = ctx.bumps.vault_token_account;

    // Update authority vault count
    authority.total_vaults = authority.total_vaults.checked_add(1).ok_or(VaultError::Overflow)?;

    // Create token account PDA
    let vault_key = vault.key();
    let token_bump = ctx.bumps.vault_token_account;
    let signer_seeds: &[&[&[u8]]] = &[&[b"vault_token", vault_key.as_ref(), &[token_bump]]];

    let rent = &ctx.accounts.rent;
    let space: usize = 165; // SPL Token Account size
    let lamports = rent.minimum_balance(space);

    // Create account via CPI
    system_program::create_account(
        CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),
            system_program::CreateAccount {
                from: ctx.accounts.user.to_account_info(),
                to: ctx.accounts.vault_token_account.to_account_info(),
            },
            signer_seeds,
        ),
        lamports,
        space as u64,
        &ctx.accounts.token_program.key(),
    )?;

    // Initialize token account using InitializeAccount3
    // Instruction 18: InitializeAccount3 { owner: Pubkey }
    let mut data = vec![18u8];
    data.extend_from_slice(vault.key().as_ref()); // owner = vault PDA

    let init_ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: ctx.accounts.token_program.key(),
        accounts: vec![
            anchor_lang::solana_program::instruction::AccountMeta::new(
                ctx.accounts.vault_token_account.key(),
                false,
            ),
            anchor_lang::solana_program::instruction::AccountMeta::new_readonly(
                ctx.accounts.mint.key(),
                false,
            ),
        ],
        data,
    };

    anchor_lang::solana_program::program::invoke_signed(
        &init_ix,
        &[
            ctx.accounts.vault_token_account.to_account_info(),
            ctx.accounts.mint.to_account_info(),
        ],
        signer_seeds,
    )?;

    // Emit event
    emit!(VaultInitialized {
        user: vault.owner,
        vault: vault.key(),
        token_account: vault.token_account,
        token_mint: vault.token_mint,
        timestamp: clock.unix_timestamp,
    });

    msg!("Vault initialized for user: {}", vault.owner);
    Ok(())
}