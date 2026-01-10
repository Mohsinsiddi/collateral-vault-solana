use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub solana_rpc_url: String,
    pub program_id: String,
    pub admin_keypair_path: String,
    pub user1_keypair_path: String,
    pub user2_keypair_path: String,
    pub auto_init: bool,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            host: env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port: env::var("PORT").unwrap_or_else(|_| "8080".to_string()).parse().unwrap(),
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL required"),
            solana_rpc_url: env::var("SOLANA_RPC_URL").unwrap_or_else(|_| "http://localhost:8899".to_string()),
            program_id: env::var("PROGRAM_ID").unwrap_or_else(|_| "11111111111111111111111111111111".to_string()),
            admin_keypair_path: env::var("ADMIN_KEYPAIR").unwrap_or_else(|_| "../keys/admin.json".to_string()),
            user1_keypair_path: env::var("USER1_KEYPAIR").unwrap_or_else(|_| "../keys/user1.json".to_string()),
            user2_keypair_path: env::var("USER2_KEYPAIR").unwrap_or_else(|_| "../keys/user2.json".to_string()),
            auto_init: env::var("AUTO_INIT").unwrap_or_else(|_| "true".to_string()) == "true",
        }
    }
}
