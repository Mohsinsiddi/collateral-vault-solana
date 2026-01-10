use anchor_lang::prelude::*;

#[error_code]
pub enum VaultError {
    #[msg("Insufficient balance for this operation")]
    InsufficientBalance,

    #[msg("Insufficient unlocked/available balance")]
    InsufficientAvailableBalance,

    #[msg("Amount must be greater than zero")]
    ZeroAmount,

    #[msg("Arithmetic overflow")]
    Overflow,

    #[msg("Unauthorized access")]
    Unauthorized,

    #[msg("Unauthorized program - not in authorized_programs list")]
    UnauthorizedProgram,

    #[msg("Vault is paused")]
    VaultPaused,

    #[msg("Invalid token mint")]
    InvalidMint,

    #[msg("Program already authorized")]
    ProgramAlreadyAuthorized,

    #[msg("Program not found in authorized list")]
    ProgramNotFound,

    #[msg("Maximum authorized programs reached")]
    MaxProgramsReached,

    #[msg("Cannot transfer to same vault")]
    SameVaultTransfer,
}