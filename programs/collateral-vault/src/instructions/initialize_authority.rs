use anchor_lang::prelude::*;
use crate::state::VaultAuthority;

#[derive(Accounts)]
pub struct InitializeAuthority<'info> {
    #[account(
        init,
        payer = admin,
        space = VaultAuthority::LEN,
        seeds = [b"authority"],
        bump
    )]
    pub authority: Account<'info, VaultAuthority>,

    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitializeAuthority>) -> Result<()> {
    let authority = &mut ctx.accounts.authority;
    
    authority.admin = ctx.accounts.admin.key();
    authority.authorized_programs = Vec::new();
    authority.bump = ctx.bumps.authority;
    authority.paused = false;
    authority.total_vaults = 0;

    msg!("Vault authority initialized with admin: {}", authority.admin);
    Ok(())
}