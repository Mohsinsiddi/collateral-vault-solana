use anchor_lang::prelude::*;
use crate::state::VaultAuthority;
use crate::errors::VaultError;
use crate::events::ProgramRevoked;

#[derive(Accounts)]
pub struct RevokeProgram<'info> {
    #[account(
        mut,
        seeds = [b"authority"],
        bump = authority.bump,
        constraint = authority.admin == admin.key() @ VaultError::Unauthorized
    )]
    pub authority: Account<'info, VaultAuthority>,

    #[account(mut)]
    pub admin: Signer<'info>,
}

pub fn handler(ctx: Context<RevokeProgram>, program_id: Pubkey) -> Result<()> {
    let authority = &mut ctx.accounts.authority;
    
    let index = authority.authorized_programs
        .iter()
        .position(|p| p == &program_id)
        .ok_or(VaultError::ProgramNotFound)?;

    authority.authorized_programs.remove(index);

    let clock = Clock::get()?;
    emit!(ProgramRevoked {
        program_id,
        revoked_by: ctx.accounts.admin.key(),
        timestamp: clock.unix_timestamp,
    });

    msg!("Program {} revoked", program_id);
    Ok(())
}