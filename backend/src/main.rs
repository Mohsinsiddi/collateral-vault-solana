use actix_web::{web, App, HttpServer, middleware};
use dotenv::dotenv;
use log::info;
use std::sync::Arc;
use tokio::sync::broadcast;

mod config;
mod db;
mod api;
mod solana;
mod services;
mod websocket;

use config::Config;
use db::Database;
use solana::SolanaClient;
use services::{VaultManager, BalanceTracker, VaultMonitor};
use websocket::WebSocketServer;

pub struct AppState {
    pub db: Database,
    pub solana: SolanaClient,
    pub config: Config,
    pub vault_manager: VaultManager,
    pub balance_tracker: BalanceTracker,
    pub ws_sender: broadcast::Sender<String>,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    env_logger::init();

    info!("========================================");
    info!("  Collateral Vault Backend");
    info!("  GoQuant Perpetual Futures DEX");
    info!("========================================");

    let config = Config::from_env();
    info!("RPC URL: {}", config.solana_rpc_url);
    info!("Program ID: {}", config.program_id);

    // Initialize database
    let db = Database::new(&config.database_url).await
        .expect("Failed to connect to database");
    info!("Database connected");

    db.run_migrations().await.expect("Failed to run migrations");
    info!("Migrations completed");

    // Initialize Solana client
    let solana = SolanaClient::new(&config);
    info!("Solana client initialized");
    info!("Admin: {}", solana.get_pubkey("admin"));
    info!("User1: {}", solana.get_pubkey("user1"));
    info!("User2: {}", solana.get_pubkey("user2"));

    // Initialize services
    let vault_manager = VaultManager::new();
    let balance_tracker = BalanceTracker::new();
    
    // WebSocket broadcast channel
    let (ws_sender, _) = broadcast::channel::<String>(100);

    // Auto-initialize if needed
    if config.auto_init {
        info!("Running auto-initialization...");
        if let Err(e) = solana.initialize_if_needed(&db).await {
            info!("Init note: {}", e);
        }
    }

    // Start vault monitor in background
    let monitor_db = db.clone();
    let monitor_solana = SolanaClient::new(&config);
    let monitor_ws = ws_sender.clone();
    tokio::spawn(async move {
        let monitor = VaultMonitor::new(monitor_db, monitor_solana, monitor_ws);
        monitor.start().await;
    });

    let app_state = Arc::new(AppState {
        db,
        solana,
        config: config.clone(),
        vault_manager,
        balance_tracker,
        ws_sender,
    });

    info!("========================================");
    info!("  Server: http://{}:{}", config.host, config.port);
    info!("  WebSocket: ws://{}:{}/ws", config.host, config.port);
    info!("========================================");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(app_state.clone()))
            .wrap(middleware::Logger::default())
            .configure(api::configure)
            .configure(websocket::configure)
    })
    .bind(format!("{}:{}", config.host, config.port))?
    .run()
    .await
}
