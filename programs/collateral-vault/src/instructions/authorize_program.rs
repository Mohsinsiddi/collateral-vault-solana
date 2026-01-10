use anchor_lang::prelude::*;
use crate::state::{VaultAuthority, MAX_AUTHORIZED_PROGRAMS};
use crate::errors::VaultError;
use crate::events::ProgramAuthorized;

#[derive(Accounts)]
pub struct AuthorizeProgram<'info> {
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

pub fn handler(ctx: Context<AuthorizeProgram>, program_id: Pubkey) -> Result<()> {
    let authority = &mut ctx.accounts.authority;
    
    require!(
        authority.authorized_programs.len() < MAX_AUTHORIZED_PROGRAMS,
        VaultError::MaxProgramsReached
    );
    
    require!(
        !authority.authorized_programs.contains(&program_id),
        VaultError::ProgramAlreadyAuthorized
    );

    authority.authorized_programs.push(program_id);

    let clock = Clock::get()?;
    emit!(ProgramAuthorized {
        program_id,
        authorized_by: ctx.accounts.admin.key(),
        timestamp: clock.unix_timestamp,
    });

    msg!("Program {} authorized", program_id);
    Ok(())
}