use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    transaction::Transaction,
    message::Message,
};
use std::str::FromStr;

const TOKEN_PROGRAM: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";

/// Transaction Builder - Build unsigned transactions for client signing
pub struct TransactionBuilder;

impl TransactionBuilder {
    /// Build deposit instruction (unsigned)
    pub fn build_deposit_instruction(
        program_id: &Pubkey,
        user: &Pubkey,
        vault: &Pubkey,
        vault_token: &Pubkey,
        user_ata: &Pubkey,
        amount: u64,
    ) -> Instruction {
        let token_program = Pubkey::from_str(TOKEN_PROGRAM).unwrap();
        
        // Deposit discriminator
        let mut data = vec![242, 35, 198, 137, 82, 225, 242, 182];
        data.extend_from_slice(&amount.to_le_bytes());

        Instruction {
            program_id: *program_id,
            accounts: vec![
                AccountMeta::new(*vault, false),
                AccountMeta::new(*vault_token, false),
                AccountMeta::new(*user_ata, false),
                AccountMeta::new(*user, true),
                AccountMeta::new_readonly(token_program, false),
            ],
            data,
        }
    }

    /// Build withdraw instruction (unsigned)
    pub fn build_withdraw_instruction(
        program_id: &Pubkey,
        user: &Pubkey,
        vault: &Pubkey,
        vault_token: &Pubkey,
        user_ata: &Pubkey,
        amount: u64,
    ) -> Instruction {
        let token_program = Pubkey::from_str(TOKEN_PROGRAM).unwrap();
        
        // Withdraw discriminator
        let mut data = vec![183, 18, 70, 156, 148, 109, 161, 34];
        data.extend_from_slice(&amount.to_le_bytes());

        Instruction {
            program_id: *program_id,
            accounts: vec![
                AccountMeta::new(*vault, false),
                AccountMeta::new(*vault_token, false),
                AccountMeta::new(*user_ata, false),
                AccountMeta::new(*user, true),
                AccountMeta::new_readonly(token_program, false),
            ],
            data,
        }
    }

    /// Serialize instruction for client
    pub fn serialize_instruction(ix: &Instruction) -> Vec<u8> {
        bincode::serialize(ix).unwrap_or_default()
    }
}
