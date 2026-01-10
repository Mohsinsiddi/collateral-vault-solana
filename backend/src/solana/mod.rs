use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_program,
    transaction::Transaction,
    sysvar::rent,
    message::Message,
};
use std::str::FromStr;
use std::fs;
use std::sync::RwLock;
use log::info;
use crate::config::Config;
use crate::db::Database;
use crate::db::queries;
use serde::Serialize;

const TOKEN_PROGRAM: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
const ATA_PROGRAM: &str = "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL";

#[derive(Serialize, Clone)]
pub struct BalanceData {
    pub owner: String,
    pub vault_address: String,
    pub total_balance: u64,
    pub locked_balance: u64,
    pub available_balance: u64,
}

pub struct SolanaClient {
    pub rpc: RpcClient,
    pub program_id: Pubkey,
    admin: Keypair,
    user1: Keypair,
    user2: Keypair,
    usdt_mint: RwLock<Option<Pubkey>>,
}

impl SolanaClient {
    pub fn new(config: &Config) -> Self {
        let rpc = RpcClient::new_with_commitment(
            config.solana_rpc_url.clone(),
            CommitmentConfig::confirmed(),
        );
        let program_id = Pubkey::from_str(&config.program_id).unwrap_or(Pubkey::default());

        let admin = Self::load_or_create_keypair(&config.admin_keypair_path);
        let user1 = Self::load_or_create_keypair(&config.user1_keypair_path);
        let user2 = Self::load_or_create_keypair(&config.user2_keypair_path);

        info!("Loaded/created keypairs");

        Self {
            rpc,
            program_id,
            admin,
            user1,
            user2,
            usdt_mint: RwLock::new(None),
        }
    }

    fn load_or_create_keypair(path: &str) -> Keypair {
        if let Ok(data) = fs::read_to_string(path) {
            if let Ok(bytes) = serde_json::from_str::<Vec<u8>>(&data) {
                if let Ok(kp) = Keypair::from_bytes(&bytes) {
                    return kp;
                }
            }
        }
        let kp = Keypair::new();
        if let Some(parent) = std::path::Path::new(path).parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, serde_json::to_string(&kp.to_bytes().to_vec()).unwrap());
        kp
    }

    pub async fn health_check(&self) -> bool {
        self.rpc.get_health().await.is_ok()
    }

    pub fn get_pubkey(&self, user: &str) -> String {
        match user {
            "admin" => self.admin.pubkey(),
            "user2" => self.user2.pubkey(),
            _ => self.user1.pubkey(),
        }.to_string()
    }

    fn get_keypair(&self, user: &str) -> &Keypair {
        match user {
            "admin" => &self.admin,
            "user2" => &self.user2,
            _ => &self.user1,
        }
    }

    fn get_mint(&self) -> Result<Pubkey, Box<dyn std::error::Error + Send + Sync>> {
        self.usdt_mint.read().unwrap().ok_or("Mint not initialized. Call /test/create-mint first".into())
    }

    fn set_mint(&self, mint: Pubkey) {
        *self.usdt_mint.write().unwrap() = Some(mint);
    }

    pub fn derive_authority_pda(&self) -> Pubkey {
        Pubkey::find_program_address(&[b"authority"], &self.program_id).0
    }

    pub fn derive_vault_pdas(&self, user: &str) -> (String, String) {
        let user_pk = Pubkey::from_str(user).unwrap_or_default();
        let (vault, _) = Pubkey::find_program_address(&[b"vault", user_pk.as_ref()], &self.program_id);
        let (token, _) = Pubkey::find_program_address(&[b"vault_token", vault.as_ref()], &self.program_id);
        (vault.to_string(), token.to_string())
    }

    fn get_ata(&self, owner: &Pubkey, mint: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(
            &[owner.as_ref(), Pubkey::from_str(TOKEN_PROGRAM).unwrap().as_ref(), mint.as_ref()],
            &Pubkey::from_str(ATA_PROGRAM).unwrap(),
        ).0
    }

    // ========== Transaction Builders (return base64 encoded) ==========
    
    pub async fn build_initialize_vault_tx(&self, user_pubkey: &str) -> Result<(String, String), Box<dyn std::error::Error + Send + Sync>> {
        let user_pk = Pubkey::from_str(user_pubkey)?;
        let mint = self.get_mint()?;
        let token_program = Pubkey::from_str(TOKEN_PROGRAM)?;
        
        let authority = self.derive_authority_pda();
        let (vault, _) = Pubkey::find_program_address(&[b"vault", user_pk.as_ref()], &self.program_id);
        let (token_pda, _) = Pubkey::find_program_address(&[b"vault_token", vault.as_ref()], &self.program_id);

        let ix = Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new(authority, false),
                AccountMeta::new(vault, false),
                AccountMeta::new_readonly(mint, false),
                AccountMeta::new(token_pda, false),
                AccountMeta::new(user_pk, true),
                AccountMeta::new_readonly(system_program::id(), false),
                AccountMeta::new_readonly(token_program, false),
                AccountMeta::new_readonly(rent::id(), false),
            ],
            data: vec![48, 191, 163, 44, 71, 129, 63, 164],
        };

        let blockhash = self.rpc.get_latest_blockhash().await?;
        let message = Message::new(&[ix], Some(&user_pk));
        let tx = Transaction::new_unsigned(message);
        
        Ok((bs58::encode(bincode::serialize(&tx)?).into_string(), blockhash.to_string()))
    }

    pub async fn build_deposit_tx(&self, user_pubkey: &str, amount: u64) -> Result<(String, String), Box<dyn std::error::Error + Send + Sync>> {
        let user_pk = Pubkey::from_str(user_pubkey)?;
        let mint = self.get_mint()?;
        let token_program = Pubkey::from_str(TOKEN_PROGRAM)?;

        let (vault, _) = Pubkey::find_program_address(&[b"vault", user_pk.as_ref()], &self.program_id);
        let (vault_token, _) = Pubkey::find_program_address(&[b"vault_token", vault.as_ref()], &self.program_id);
        let user_ata = self.get_ata(&user_pk, &mint);

        let mut data = vec![242, 35, 198, 137, 82, 225, 242, 182];
        data.extend_from_slice(&amount.to_le_bytes());

        let ix = Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new(vault, false),
                AccountMeta::new(vault_token, false),
                AccountMeta::new(user_ata, false),
                AccountMeta::new(user_pk, true),
                AccountMeta::new_readonly(token_program, false),
            ],
            data,
        };

        let blockhash = self.rpc.get_latest_blockhash().await?;
        let message = Message::new(&[ix], Some(&user_pk));
        let tx = Transaction::new_unsigned(message);
        
        Ok((bs58::encode(bincode::serialize(&tx)?).into_string(), blockhash.to_string()))
    }

    pub async fn build_withdraw_tx(&self, user_pubkey: &str, amount: u64) -> Result<(String, String), Box<dyn std::error::Error + Send + Sync>> {
        let user_pk = Pubkey::from_str(user_pubkey)?;
        let mint = self.get_mint()?;
        let token_program = Pubkey::from_str(TOKEN_PROGRAM)?;

        let (vault, _) = Pubkey::find_program_address(&[b"vault", user_pk.as_ref()], &self.program_id);
        let (vault_token, _) = Pubkey::find_program_address(&[b"vault_token", vault.as_ref()], &self.program_id);
        let user_ata = self.get_ata(&user_pk, &mint);

        let mut data = vec![183, 18, 70, 156, 148, 109, 161, 34];
        data.extend_from_slice(&amount.to_le_bytes());

        let ix = Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new(vault, false),
                AccountMeta::new(vault_token, false),
                AccountMeta::new(user_ata, false),
                AccountMeta::new(user_pk, true),
                AccountMeta::new_readonly(token_program, false),
            ],
            data,
        };

        let blockhash = self.rpc.get_latest_blockhash().await?;
        let message = Message::new(&[ix], Some(&user_pk));
        let tx = Transaction::new_unsigned(message);
        
        Ok((bs58::encode(bincode::serialize(&tx)?).into_string(), blockhash.to_string()))
    }

    // ========== Auto-initialization ==========

    pub async fn initialize_if_needed(&self, db: &Database) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Ok(Some(cfg)) = queries::get_config(&db.pool, "initialized").await {
            if cfg.value == "true" {
                if let Ok(Some(mint_cfg)) = queries::get_config(&db.pool, "usdt_mint").await {
                    if let Ok(mint) = Pubkey::from_str(&mint_cfg.value) {
                        self.set_mint(mint);
                        info!("Loaded existing mint: {}", mint_cfg.value);
                    }
                }
                return Ok(());
            }
        }

        info!("Running first-time initialization...");

        self.airdrop("admin").await?;
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;

        let mint = self.create_test_mint().await?;
        queries::set_config(&db.pool, "usdt_mint", &mint).await?;

        if let Err(e) = self.initialize_authority().await {
            info!("Authority init: {}", e);
        }

        if let Err(e) = self.authorize_admin().await {
            info!("Authorize admin: {}", e);
        }

        self.airdrop("user1").await.ok();
        self.airdrop("user2").await.ok();

        queries::set_config(&db.pool, "initialized", "true").await?;
        info!("Initialization complete!");

        Ok(())
    }

    pub async fn airdrop(&self, user: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let pubkey = Pubkey::from_str(&self.get_pubkey(user))?;
        let sig = self.rpc.request_airdrop(&pubkey, 2_000_000_000).await?;
        
        loop {
            let confirmed = self.rpc.confirm_transaction(&sig).await?;
            if confirmed { break; }
            tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
        }
        
        Ok(sig.to_string())
    }

    pub async fn create_test_mint(&self) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let mint_kp = Keypair::new();
        let token_program = Pubkey::from_str(TOKEN_PROGRAM)?;

        let rent_amount = self.rpc.get_minimum_balance_for_rent_exemption(82).await?;

        let create_ix = solana_sdk::system_instruction::create_account(
            &self.admin.pubkey(),
            &mint_kp.pubkey(),
            rent_amount,
            82,
            &token_program,
        );

        let mut init_data = vec![20u8, 6];
        init_data.extend_from_slice(self.admin.pubkey().as_ref());
        init_data.push(0);

        let init_ix = Instruction {
            program_id: token_program,
            accounts: vec![AccountMeta::new(mint_kp.pubkey(), false)],
            data: init_data,
        };

        let blockhash = self.rpc.get_latest_blockhash().await?;
        let tx = Transaction::new_signed_with_payer(
            &[create_ix, init_ix],
            Some(&self.admin.pubkey()),
            &[&self.admin, &mint_kp],
            blockhash,
        );

        self.rpc.send_and_confirm_transaction(&tx).await?;
        self.set_mint(mint_kp.pubkey());

        Ok(mint_kp.pubkey().to_string())
    }

    pub async fn mint_tokens(&self, user: &str, amount: u64) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let mint = self.get_mint()?;
        let user_pk = Pubkey::from_str(&self.get_pubkey(user))?;
        let token_program = Pubkey::from_str(TOKEN_PROGRAM)?;
        let ata_program = Pubkey::from_str(ATA_PROGRAM)?;

        let ata = self.get_ata(&user_pk, &mint);

        let create_ata_ix = Instruction {
            program_id: ata_program,
            accounts: vec![
                AccountMeta::new(self.admin.pubkey(), true),
                AccountMeta::new(ata, false),
                AccountMeta::new_readonly(user_pk, false),
                AccountMeta::new_readonly(mint, false),
                AccountMeta::new_readonly(system_program::id(), false),
                AccountMeta::new_readonly(token_program, false),
            ],
            data: vec![1],
        };

        let mut mint_data = vec![7u8];
        mint_data.extend_from_slice(&amount.to_le_bytes());

        let mint_ix = Instruction {
            program_id: token_program,
            accounts: vec![
                AccountMeta::new(mint, false),
                AccountMeta::new(ata, false),
                AccountMeta::new_readonly(self.admin.pubkey(), true),
            ],
            data: mint_data,
        };

        let blockhash = self.rpc.get_latest_blockhash().await?;
        let tx = Transaction::new_signed_with_payer(
            &[create_ata_ix, mint_ix],
            Some(&self.admin.pubkey()),
            &[&self.admin],
            blockhash,
        );

        let sig = self.rpc.send_and_confirm_transaction(&tx).await?;
        Ok(sig.to_string())
    }

    async fn initialize_authority(&self) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let authority_pda = self.derive_authority_pda();

        let ix = Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new(authority_pda, false),
                AccountMeta::new(self.admin.pubkey(), true),
                AccountMeta::new_readonly(system_program::id(), false),
            ],
            data: vec![13, 186, 25, 16, 218, 31, 90, 1],
        };

        let blockhash = self.rpc.get_latest_blockhash().await?;
        let tx = Transaction::new_signed_with_payer(
            &[ix],
            Some(&self.admin.pubkey()),
            &[&self.admin],
            blockhash,
        );

        let sig = self.rpc.send_and_confirm_transaction(&tx).await?;
        Ok(sig.to_string())
    }

    async fn authorize_admin(&self) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let authority_pda = self.derive_authority_pda();
        
        // authorize_program discriminator: [75, 26, 98, 253, 17, 11, 56, 121]
        let mut data = vec![75, 26, 98, 253, 17, 11, 56, 121];
        data.extend_from_slice(self.admin.pubkey().as_ref()); // program_id to authorize

        let ix = Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new(authority_pda, false),
                AccountMeta::new(self.admin.pubkey(), true),
            ],
            data,
        };

        let blockhash = self.rpc.get_latest_blockhash().await?;
        let tx = Transaction::new_signed_with_payer(
            &[ix],
            Some(&self.admin.pubkey()),
            &[&self.admin],
            blockhash,
        );

        let sig = self.rpc.send_and_confirm_transaction(&tx).await?;
        Ok(sig.to_string())
    }

    pub async fn test_initialize_vault(&self, user: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let user_kp = self.get_keypair(user);
        let user_pk = user_kp.pubkey();
        let mint = self.get_mint()?;
        let token_program = Pubkey::from_str(TOKEN_PROGRAM)?;

        let authority = self.derive_authority_pda();
        let (vault, _) = Pubkey::find_program_address(&[b"vault", user_pk.as_ref()], &self.program_id);
        let (token_pda, _) = Pubkey::find_program_address(&[b"vault_token", vault.as_ref()], &self.program_id);

        let ix = Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new(authority, false),
                AccountMeta::new(vault, false),
                AccountMeta::new_readonly(mint, false),
                AccountMeta::new(token_pda, false),
                AccountMeta::new(user_pk, true),
                AccountMeta::new_readonly(system_program::id(), false),
                AccountMeta::new_readonly(token_program, false),
                AccountMeta::new_readonly(rent::id(), false),
            ],
            data: vec![48, 191, 163, 44, 71, 129, 63, 164],
        };

        let blockhash = self.rpc.get_latest_blockhash().await?;
        let tx = Transaction::new_signed_with_payer(&[ix], Some(&user_pk), &[user_kp], blockhash);
        let sig = self.rpc.send_and_confirm_transaction(&tx).await?;
        Ok(sig.to_string())
    }

    pub async fn test_deposit(&self, user: &str, amount: u64) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let user_kp = self.get_keypair(user);
        let user_pk = user_kp.pubkey();
        let mint = self.get_mint()?;
        let token_program = Pubkey::from_str(TOKEN_PROGRAM)?;

        let (vault, _) = Pubkey::find_program_address(&[b"vault", user_pk.as_ref()], &self.program_id);
        let (vault_token, _) = Pubkey::find_program_address(&[b"vault_token", vault.as_ref()], &self.program_id);
        let user_ata = self.get_ata(&user_pk, &mint);

        let mut data = vec![242, 35, 198, 137, 82, 225, 242, 182];
        data.extend_from_slice(&amount.to_le_bytes());

        let ix = Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new(vault, false),
                AccountMeta::new(vault_token, false),
                AccountMeta::new(user_ata, false),
                AccountMeta::new(user_pk, true),
                AccountMeta::new_readonly(token_program, false),
            ],
            data,
        };

        let blockhash = self.rpc.get_latest_blockhash().await?;
        let tx = Transaction::new_signed_with_payer(&[ix], Some(&user_pk), &[user_kp], blockhash);
        let sig = self.rpc.send_and_confirm_transaction(&tx).await?;
        Ok(sig.to_string())
    }

    pub async fn test_withdraw(&self, user: &str, amount: u64) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let user_kp = self.get_keypair(user);
        let user_pk = user_kp.pubkey();
        let mint = self.get_mint()?;
        let token_program = Pubkey::from_str(TOKEN_PROGRAM)?;

        let (vault, _) = Pubkey::find_program_address(&[b"vault", user_pk.as_ref()], &self.program_id);
        let (vault_token, _) = Pubkey::find_program_address(&[b"vault_token", vault.as_ref()], &self.program_id);
        let user_ata = self.get_ata(&user_pk, &mint);

        let mut data = vec![183, 18, 70, 156, 148, 109, 161, 34];
        data.extend_from_slice(&amount.to_le_bytes());

        let ix = Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new(vault, false),
                AccountMeta::new(vault_token, false),
                AccountMeta::new(user_ata, false),
                AccountMeta::new(user_pk, true),
                AccountMeta::new_readonly(token_program, false),
            ],
            data,
        };

        let blockhash = self.rpc.get_latest_blockhash().await?;
        let tx = Transaction::new_signed_with_payer(&[ix], Some(&user_pk), &[user_kp], blockhash);
        let sig = self.rpc.send_and_confirm_transaction(&tx).await?;
        Ok(sig.to_string())
    }

    pub async fn test_lock(&self, user: &str, amount: u64) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let user_pk = Pubkey::from_str(&self.get_pubkey(user))?;
        let authority = self.derive_authority_pda();
        let (vault, _) = Pubkey::find_program_address(&[b"vault", user_pk.as_ref()], &self.program_id);

        let mut data = vec![161, 216, 135, 122, 12, 104, 211, 101];
        data.extend_from_slice(&amount.to_le_bytes());

        let ix = Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new_readonly(authority, false),
                AccountMeta::new(vault, false),
                AccountMeta::new_readonly(user_pk, false),
                AccountMeta::new_readonly(self.admin.pubkey(), true),
            ],
            data,
        };

        let blockhash = self.rpc.get_latest_blockhash().await?;
        let tx = Transaction::new_signed_with_payer(&[ix], Some(&self.admin.pubkey()), &[&self.admin], blockhash);
        let sig = self.rpc.send_and_confirm_transaction(&tx).await?;
        Ok(sig.to_string())
    }

    pub async fn test_unlock(&self, user: &str, amount: u64) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let user_pk = Pubkey::from_str(&self.get_pubkey(user))?;
        let authority = self.derive_authority_pda();
        let (vault, _) = Pubkey::find_program_address(&[b"vault", user_pk.as_ref()], &self.program_id);

        let mut data = vec![167, 213, 221, 147, 129, 209, 132, 190];
        data.extend_from_slice(&amount.to_le_bytes());

        let ix = Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new_readonly(authority, false),
                AccountMeta::new(vault, false),
                AccountMeta::new_readonly(user_pk, false),
                AccountMeta::new_readonly(self.admin.pubkey(), true),
            ],
            data,
        };

        let blockhash = self.rpc.get_latest_blockhash().await?;
        let tx = Transaction::new_signed_with_payer(&[ix], Some(&self.admin.pubkey()), &[&self.admin], blockhash);
        let sig = self.rpc.send_and_confirm_transaction(&tx).await?;
        Ok(sig.to_string())
    }

    pub async fn test_transfer(&self, from: &str, to: &str, amount: u64) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let from_pk = Pubkey::from_str(&self.get_pubkey(from))?;
        let to_pk = Pubkey::from_str(&self.get_pubkey(to))?;
        let token_program = Pubkey::from_str(TOKEN_PROGRAM)?;

        let authority = self.derive_authority_pda();
        let (from_vault, _) = Pubkey::find_program_address(&[b"vault", from_pk.as_ref()], &self.program_id);
        let (from_token, _) = Pubkey::find_program_address(&[b"vault_token", from_vault.as_ref()], &self.program_id);
        let (to_vault, _) = Pubkey::find_program_address(&[b"vault", to_pk.as_ref()], &self.program_id);
        let (to_token, _) = Pubkey::find_program_address(&[b"vault_token", to_vault.as_ref()], &self.program_id);

        let mut data = vec![157, 163, 63, 27, 242, 72, 251, 97];
        data.extend_from_slice(&amount.to_le_bytes());

        let ix = Instruction {
            program_id: self.program_id,
            accounts: vec![
                AccountMeta::new_readonly(authority, false),
                AccountMeta::new(from_vault, false),
                AccountMeta::new_readonly(from_pk, false),
                AccountMeta::new(to_vault, false),
                AccountMeta::new_readonly(to_pk, false),
                AccountMeta::new(from_token, false),
                AccountMeta::new(to_token, false),
                AccountMeta::new_readonly(token_program, false),
                AccountMeta::new_readonly(self.admin.pubkey(), true),
            ],
            data,
        };

        let blockhash = self.rpc.get_latest_blockhash().await?;
        let tx = Transaction::new_signed_with_payer(&[ix], Some(&self.admin.pubkey()), &[&self.admin], blockhash);
        let sig = self.rpc.send_and_confirm_transaction(&tx).await?;
        Ok(sig.to_string())
    }

    pub async fn fetch_vault_balance(&self, user_pubkey: &str) -> Result<BalanceData, Box<dyn std::error::Error + Send + Sync>> {
        let user = Pubkey::from_str(user_pubkey)?;
        let (vault, _) = Pubkey::find_program_address(&[b"vault", user.as_ref()], &self.program_id);

        let data = self.rpc.get_account_data(&vault).await?;
        if data.len() < 136 {
            return Err("Invalid vault data".into());
        }

        let d = &data[8..];
        Ok(BalanceData {
            owner: user_pubkey.to_string(),
            vault_address: vault.to_string(),
            total_balance: u64::from_le_bytes(d[96..104].try_into()?),
            locked_balance: u64::from_le_bytes(d[104..112].try_into()?),
            available_balance: u64::from_le_bytes(d[112..120].try_into()?),
        })
    }
}
