use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
};
use std::str::FromStr;
use log::info;

const TOKEN_PROGRAM: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";

/// CPI Manager - Handle Cross-Program Invocations to Vault Program
/// Used by: Position Manager, Liquidation Engine, Settlement Relayer
pub struct CPIManager {
    program_id: Pubkey,
}

impl CPIManager {
    pub fn new(program_id: &str) -> Self {
        info!("CPIManager initialized for program: {}", program_id);
        Self {
            program_id: Pubkey::from_str(program_id).unwrap_or_default(),
        }
    }

    /// Build lock_collateral CPI instruction
    /// Called when opening a leveraged position
    pub fn build_lock_instruction(
        &self,
        authority_pda: &Pubkey,
        vault: &Pubkey,
        user: &Pubkey,
        caller: &Pubkey,
        amount: u64,
    ) -> Instruction {
        let mut data = vec![161, 216, 135, 122, 12, 104, 211, 101]; // lock_collateral discriminator
        data.extend_from_slice(&amount.to_le_bytes());

        Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new_readonly(*authority_pda, false),
                AccountMeta::new(*vault, false),
                AccountMeta::new_readonly(*user, false),
                AccountMeta::new_readonly(*caller, true),
            ],
            data,
        }
    }

    /// Build unlock_collateral CPI instruction
    /// Called when closing a position
    pub fn build_unlock_instruction(
        &self,
        authority_pda: &Pubkey,
        vault: &Pubkey,
        user: &Pubkey,
        caller: &Pubkey,
        amount: u64,
    ) -> Instruction {
        let mut data = vec![167, 213, 221, 147, 129, 209, 132, 190]; // unlock_collateral discriminator
        data.extend_from_slice(&amount.to_le_bytes());

        Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new_readonly(*authority_pda, false),
                AccountMeta::new(*vault, false),
                AccountMeta::new_readonly(*user, false),
                AccountMeta::new_readonly(*caller, true),
            ],
            data,
        }
    }

    /// Build transfer_collateral CPI instruction
    /// Called for settlements and liquidations
    pub fn build_transfer_instruction(
        &self,
        authority_pda: &Pubkey,
        from_vault: &Pubkey,
        from_user: &Pubkey,
        to_vault: &Pubkey,
        to_user: &Pubkey,
        from_token: &Pubkey,
        to_token: &Pubkey,
        caller: &Pubkey,
        amount: u64,
    ) -> Instruction {
        let token_program = Pubkey::from_str(TOKEN_PROGRAM).unwrap();
        let mut data = vec![157, 163, 63, 27, 242, 72, 251, 97]; // transfer_collateral discriminator
        data.extend_from_slice(&amount.to_le_bytes());

        Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new_readonly(*authority_pda, false),
                AccountMeta::new(*from_vault, false),
                AccountMeta::new_readonly(*from_user, false),
                AccountMeta::new(*to_vault, false),
                AccountMeta::new_readonly(*to_user, false),
                AccountMeta::new(*from_token, false),
                AccountMeta::new(*to_token, false),
                AccountMeta::new_readonly(token_program, false),
                AccountMeta::new_readonly(*caller, true),
            ],
            data,
        }
    }

    /// Derive vault PDA for a user
    pub fn derive_vault_pda(&self, user: &Pubkey) -> (Pubkey, u8) {
        Pubkey::find_program_address(&[b"vault", user.as_ref()], &self.program_id)
    }

    /// Derive vault token account PDA
    pub fn derive_vault_token_pda(&self, vault: &Pubkey) -> (Pubkey, u8) {
        Pubkey::find_program_address(&[b"vault_token", vault.as_ref()], &self.program_id)
    }

    /// Derive authority PDA
    pub fn derive_authority_pda(&self) -> (Pubkey, u8) {
        Pubkey::find_program_address(&[b"authority"], &self.program_id)
    }

    /// Get program ID
    pub fn program_id(&self) -> &Pubkey {
        &self.program_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_derive_pdas() {
        let cpi = CPIManager::new("DGsWtk49ywqAJ8tzib4DiFtBPc9tBqdR2RDcyB5vZFAA");
        let user = Pubkey::from_str("9F3KHQf2tJwcuwNxZugKgFnXeS7kyYhAvf16NSJHQjv8").unwrap();
        
        let (vault, _) = cpi.derive_vault_pda(&user);
        let (token, _) = cpi.derive_vault_token_pda(&vault);
        let (authority, _) = cpi.derive_authority_pda();
        
        assert!(!vault.to_string().is_empty());
        assert!(!token.to_string().is_empty());
        assert!(!authority.to_string().is_empty());
    }

    #[test]
    fn test_build_lock_instruction() {
        let cpi = CPIManager::new("DGsWtk49ywqAJ8tzib4DiFtBPc9tBqdR2RDcyB5vZFAA");
        let authority = Pubkey::new_unique();
        let vault = Pubkey::new_unique();
        let user = Pubkey::new_unique();
        let caller = Pubkey::new_unique();
        
        let ix = cpi.build_lock_instruction(&authority, &vault, &user, &caller, 1000000);
        
        assert_eq!(ix.accounts.len(), 4);
        assert_eq!(ix.data[0..8], [161, 216, 135, 122, 12, 104, 211, 101]);
    }
}
