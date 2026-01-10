use actix_web::{web, HttpRequest, HttpResponse};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use log::info;
use serde_json::json;
use crate::AppState;
use crate::db::queries;
use crate::websocket::WebSocketServer;

pub fn configure(cfg: &mut web::ServiceConfig) {
    // Production API endpoints (as per assignment)
    cfg.service(
        web::scope("/vault")
            .route("/initialize", web::post().to(initialize_vault))
            .route("/deposit", web::post().to(deposit))
            .route("/withdraw", web::post().to(withdraw))
            .route("/lock", web::post().to(lock_collateral))
            .route("/unlock", web::post().to(unlock_collateral))
            .route("/transfer", web::post().to(transfer_collateral))
            .route("/balance/{user}", web::get().to(get_balance))
            .route("/transactions/{user}", web::get().to(get_transactions))
            .route("/tvl", web::get().to(get_tvl))
    )
    // Additional API endpoints
    .service(
        web::scope("/api")
            .route("/health", web::get().to(health))
            .route("/vaults", web::get().to(get_all_vaults))
            .route("/discrepancies", web::get().to(get_discrepancies))
            .route("/audit/{vault_id}", web::get().to(get_audit_logs))
    )
    // Test endpoints (dev only - signs transactions)
    .service(
        web::scope("/test")
            .route("/health", web::get().to(test_health))
            .route("/airdrop/{user}", web::post().to(airdrop))
            .route("/create-mint", web::post().to(create_mint))
            .route("/mint-tokens/{user}", web::post().to(mint_tokens))
            .route("/initialize-vault/{user}", web::post().to(test_initialize_vault))
            .route("/deposit", web::post().to(test_deposit))
            .route("/withdraw", web::post().to(test_withdraw))
            .route("/lock", web::post().to(test_lock))
            .route("/unlock", web::post().to(test_unlock))
            .route("/transfer", web::post().to(test_transfer))
            .route("/balance/{user}", web::get().to(get_test_balance))
    );
}

// ========== Response Types ==========

#[derive(Serialize)]
struct ApiResponse<T: Serialize> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    fn ok(data: T) -> HttpResponse {
        HttpResponse::Ok().json(Self { success: true, data: Some(data), error: None })
    }
    fn err(msg: &str) -> HttpResponse {
        HttpResponse::BadRequest().json(ApiResponse::<()> { success: false, data: None, error: Some(msg.to_string()) })
    }
}

#[derive(Serialize)]
struct HealthData {
    status: String,
    program_id: String,
    solana_connected: bool,
    db_connected: bool,
}

#[derive(Serialize)]
struct TxResult {
    signature: String,
}

#[derive(Serialize)]
struct TvlData {
    total_tvl: u64,
    vault_count: u64,
}

#[derive(Serialize)]
struct UnsignedTxResponse {
    transaction: String,  // Base64 encoded
    message: String,
}

#[derive(Deserialize)]
struct InitializeRequest {
    user_pubkey: String,
}

#[derive(Deserialize)]
struct AmountRequest {
    amount: u64,
    user: Option<String>,
    user_pubkey: Option<String>,
}

#[derive(Deserialize)]
struct TransferRequest {
    amount: u64,
    from: Option<String>,
    to: Option<String>,
    from_pubkey: Option<String>,
    to_pubkey: Option<String>,
}

// ========== Production Endpoints ==========

/// POST /vault/initialize - Create new vault (returns unsigned tx)
async fn initialize_vault(
    state: web::Data<Arc<AppState>>,
    req: web::Json<InitializeRequest>,
    http_req: HttpRequest,
) -> HttpResponse {
    let user_pubkey = &req.user_pubkey;
    info!("Initialize vault request for: {}", user_pubkey);
    
    // Log audit
    let ip = http_req.connection_info().peer_addr().map(|s| s.to_string());
    let _ = queries::create_audit_log(
        &state.db.pool,
        None,
        "initialize_vault_request",
        Some(user_pubkey),
        Some(json!({"user_pubkey": user_pubkey})),
        ip.as_deref(),
    ).await;

    // Build unsigned transaction
    match state.solana.build_initialize_vault_tx(user_pubkey).await {
        Ok(tx_data) => ApiResponse::ok(UnsignedTxResponse {
            transaction: tx_data.0,
            message: tx_data.1,
        }),
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

/// POST /vault/deposit - Deposit collateral (returns unsigned tx)
async fn deposit(
    state: web::Data<Arc<AppState>>,
    req: web::Json<AmountRequest>,
) -> HttpResponse {
    let user_pubkey = req.user_pubkey.as_ref().unwrap_or(&"".to_string()).clone();
    if user_pubkey.is_empty() {
        return ApiResponse::<()>::err("user_pubkey is required");
    }

    // Validate
    if let Err(e) = state.vault_manager.validate_deposit(req.amount) {
        return ApiResponse::<()>::err(&e);
    }

    match state.solana.build_deposit_tx(&user_pubkey, req.amount).await {
        Ok(tx_data) => ApiResponse::ok(UnsignedTxResponse {
            transaction: tx_data.0,
            message: format!("Deposit {} USDT", req.amount as f64 / 1_000_000.0),
        }),
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

/// POST /vault/withdraw - Withdraw collateral (returns unsigned tx)
async fn withdraw(
    state: web::Data<Arc<AppState>>,
    req: web::Json<AmountRequest>,
) -> HttpResponse {
    let user_pubkey = req.user_pubkey.as_ref().unwrap_or(&"".to_string()).clone();
    if user_pubkey.is_empty() {
        return ApiResponse::<()>::err("user_pubkey is required");
    }

    // Check balance first
    match state.solana.fetch_vault_balance(&user_pubkey).await {
        Ok(balance) => {
            if let Err(e) = state.vault_manager.validate_withdrawal(req.amount, balance.available_balance) {
                return ApiResponse::<()>::err(&e);
            }
        }
        Err(e) => return ApiResponse::<()>::err(&e.to_string()),
    }

    match state.solana.build_withdraw_tx(&user_pubkey, req.amount).await {
        Ok(tx_data) => ApiResponse::ok(UnsignedTxResponse {
            transaction: tx_data.0,
            message: format!("Withdraw {} USDT", req.amount as f64 / 1_000_000.0),
        }),
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

/// POST /vault/lock - Lock collateral (internal CPI)
async fn lock_collateral(
    state: web::Data<Arc<AppState>>,
    req: web::Json<AmountRequest>,
) -> HttpResponse {
    let user = req.user.clone().unwrap_or_else(|| "user1".into());
    
    // Check balance first
    let pubkey = state.solana.get_pubkey(&user);
    match state.solana.fetch_vault_balance(&pubkey).await {
        Ok(balance) => {
            if let Err(e) = state.vault_manager.validate_lock(req.amount, balance.available_balance) {
                return ApiResponse::<()>::err(&e);
            }
        }
        Err(e) => return ApiResponse::<()>::err(&e.to_string()),
    }

    match state.solana.test_lock(&user, req.amount).await {
        Ok(sig) => {
            update_db_and_broadcast(&state, &user, "lock", req.amount, &sig).await;
            ApiResponse::ok(TxResult { signature: sig })
        }
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

/// POST /vault/unlock - Unlock collateral (internal CPI)
async fn unlock_collateral(
    state: web::Data<Arc<AppState>>,
    req: web::Json<AmountRequest>,
) -> HttpResponse {
    let user = req.user.clone().unwrap_or_else(|| "user1".into());
    
    // Check balance first
    let pubkey = state.solana.get_pubkey(&user);
    match state.solana.fetch_vault_balance(&pubkey).await {
        Ok(balance) => {
            if let Err(e) = state.vault_manager.validate_unlock(req.amount, balance.locked_balance) {
                return ApiResponse::<()>::err(&e);
            }
        }
        Err(e) => return ApiResponse::<()>::err(&e.to_string()),
    }

    match state.solana.test_unlock(&user, req.amount).await {
        Ok(sig) => {
            update_db_and_broadcast(&state, &user, "unlock", req.amount, &sig).await;
            ApiResponse::ok(TxResult { signature: sig })
        }
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

/// POST /vault/transfer - Transfer collateral between vaults
async fn transfer_collateral(
    state: web::Data<Arc<AppState>>,
    req: web::Json<TransferRequest>,
) -> HttpResponse {
    let from = req.from.clone().unwrap_or_else(|| "user1".into());
    let to = req.to.clone().unwrap_or_else(|| "user2".into());

    match state.solana.test_transfer(&from, &to, req.amount).await {
        Ok(sig) => {
            update_db_and_broadcast(&state, &from, "transfer_out", req.amount, &sig).await;
            update_db_and_broadcast(&state, &to, "transfer_in", req.amount, &sig).await;
            ApiResponse::ok(TxResult { signature: sig })
        }
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

/// GET /vault/balance/:user - Get vault balance
async fn get_balance(state: web::Data<Arc<AppState>>, path: web::Path<String>) -> HttpResponse {
    let user = path.into_inner();
    match state.solana.fetch_vault_balance(&user).await {
        Ok(b) => ApiResponse::ok(b),
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

/// GET /vault/transactions/:user - Transaction history
async fn get_transactions(state: web::Data<Arc<AppState>>, path: web::Path<String>) -> HttpResponse {
    let user = path.into_inner();
    match queries::get_vault_by_owner(&state.db.pool, &user).await {
        Ok(Some(vault)) => match queries::get_transactions(&state.db.pool, vault.id).await {
            Ok(txs) => ApiResponse::ok(txs),
            Err(e) => ApiResponse::<()>::err(&e.to_string()),
        },
        _ => ApiResponse::<()>::err("Vault not found"),
    }
}

/// GET /vault/tvl - Total value locked
async fn get_tvl(state: web::Data<Arc<AppState>>) -> HttpResponse {
    match queries::get_tvl(&state.db.pool).await {
        Ok(tvl) => {
            let count = queries::get_all_vaults(&state.db.pool).await.map(|v| v.len()).unwrap_or(0);
            ApiResponse::ok(TvlData { total_tvl: tvl as u64, vault_count: count as u64 })
        }
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

// ========== Additional API Endpoints ==========

async fn health(state: web::Data<Arc<AppState>>) -> HttpResponse {
    let solana_ok = state.solana.health_check().await;
    let db_ok = sqlx::query("SELECT 1").execute(&state.db.pool).await.is_ok();
    ApiResponse::ok(HealthData {
        status: "ok".into(),
        program_id: state.config.program_id.clone(),
        solana_connected: solana_ok,
        db_connected: db_ok,
    })
}

async fn get_all_vaults(state: web::Data<Arc<AppState>>) -> HttpResponse {
    match queries::get_all_vaults(&state.db.pool).await {
        Ok(vaults) => ApiResponse::ok(vaults),
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

async fn get_discrepancies(state: web::Data<Arc<AppState>>) -> HttpResponse {
    match queries::get_discrepancies(&state.db.pool).await {
        Ok(logs) => ApiResponse::ok(logs),
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

async fn get_audit_logs(state: web::Data<Arc<AppState>>, path: web::Path<i32>) -> HttpResponse {
    let vault_id = path.into_inner();
    match queries::get_audit_logs(&state.db.pool, vault_id, 100).await {
        Ok(logs) => ApiResponse::ok(logs),
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

// ========== Test Endpoints (Dev Only) ==========

async fn test_health(state: web::Data<Arc<AppState>>) -> HttpResponse {
    ApiResponse::ok(json!({
        "status": "test endpoints ready",
        "admin": state.solana.get_pubkey("admin"),
        "user1": state.solana.get_pubkey("user1"),
        "user2": state.solana.get_pubkey("user2")
    }))
}

async fn airdrop(state: web::Data<Arc<AppState>>, path: web::Path<String>) -> HttpResponse {
    let user = path.into_inner();
    info!("Airdropping to {}", user);
    match state.solana.airdrop(&user).await {
        Ok(sig) => ApiResponse::ok(TxResult { signature: sig }),
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

async fn create_mint(state: web::Data<Arc<AppState>>) -> HttpResponse {
    info!("Creating test mint");
    match state.solana.create_test_mint().await {
        Ok(mint) => {
            let _ = queries::set_config(&state.db.pool, "usdt_mint", &mint).await;
            ApiResponse::ok(json!({ "mint": mint }))
        }
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

async fn mint_tokens(
    state: web::Data<Arc<AppState>>,
    path: web::Path<String>,
    req: Option<web::Json<AmountRequest>>,
) -> HttpResponse {
    let user = path.into_inner();
    let amount = req.map(|r| r.amount).unwrap_or(1_000_000_000_000);
    info!("Minting {} tokens to {}", amount, user);
    match state.solana.mint_tokens(&user, amount).await {
        Ok(sig) => ApiResponse::ok(TxResult { signature: sig }),
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

async fn test_initialize_vault(state: web::Data<Arc<AppState>>, path: web::Path<String>) -> HttpResponse {
    let user = path.into_inner();
    info!("Initializing vault for {}", user);
    match state.solana.test_initialize_vault(&user).await {
        Ok(sig) => {
            let pubkey = state.solana.get_pubkey(&user);
            let (vault_pda, token_pda) = state.solana.derive_vault_pdas(&pubkey);
            let _ = queries::create_vault(&state.db.pool, &pubkey, &vault_pda, &token_pda).await;
            
            // Audit log
            if let Ok(Some(vault)) = queries::get_vault_by_owner(&state.db.pool, &pubkey).await {
                let _ = queries::create_audit_log(
                    &state.db.pool,
                    Some(vault.id),
                    "vault_initialized",
                    Some(&pubkey),
                    Some(json!({"signature": sig})),
                    None,
                ).await;
            }
            
            ApiResponse::ok(TxResult { signature: sig })
        }
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

async fn test_deposit(state: web::Data<Arc<AppState>>, req: web::Json<AmountRequest>) -> HttpResponse {
    let user = req.user.clone().unwrap_or_else(|| "user1".into());
    
    if let Err(e) = state.vault_manager.validate_deposit(req.amount) {
        return ApiResponse::<()>::err(&e);
    }
    
    info!("Deposit {} for {}", req.amount, user);
    match state.solana.test_deposit(&user, req.amount).await {
        Ok(sig) => {
            update_db_and_broadcast(&state, &user, "deposit", req.amount, &sig).await;
            ApiResponse::ok(TxResult { signature: sig })
        }
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

async fn test_withdraw(state: web::Data<Arc<AppState>>, req: web::Json<AmountRequest>) -> HttpResponse {
    let user = req.user.clone().unwrap_or_else(|| "user1".into());
    info!("Withdraw {} for {}", req.amount, user);
    match state.solana.test_withdraw(&user, req.amount).await {
        Ok(sig) => {
            update_db_and_broadcast(&state, &user, "withdraw", req.amount, &sig).await;
            ApiResponse::ok(TxResult { signature: sig })
        }
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

async fn test_lock(state: web::Data<Arc<AppState>>, req: web::Json<AmountRequest>) -> HttpResponse {
    let user = req.user.clone().unwrap_or_else(|| "user1".into());
    info!("Lock {} for {}", req.amount, user);
    match state.solana.test_lock(&user, req.amount).await {
        Ok(sig) => {
            update_db_and_broadcast(&state, &user, "lock", req.amount, &sig).await;
            ApiResponse::ok(TxResult { signature: sig })
        }
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

async fn test_unlock(state: web::Data<Arc<AppState>>, req: web::Json<AmountRequest>) -> HttpResponse {
    let user = req.user.clone().unwrap_or_else(|| "user1".into());
    info!("Unlock {} for {}", req.amount, user);
    match state.solana.test_unlock(&user, req.amount).await {
        Ok(sig) => {
            update_db_and_broadcast(&state, &user, "unlock", req.amount, &sig).await;
            ApiResponse::ok(TxResult { signature: sig })
        }
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

async fn test_transfer(state: web::Data<Arc<AppState>>, req: web::Json<TransferRequest>) -> HttpResponse {
    let from = req.from.clone().unwrap_or_else(|| "user1".into());
    let to = req.to.clone().unwrap_or_else(|| "user2".into());
    info!("Transfer {} from {} to {}", req.amount, from, to);
    match state.solana.test_transfer(&from, &to, req.amount).await {
        Ok(sig) => {
            update_db_and_broadcast(&state, &from, "transfer_out", req.amount, &sig).await;
            update_db_and_broadcast(&state, &to, "transfer_in", req.amount, &sig).await;
            ApiResponse::ok(TxResult { signature: sig })
        }
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

async fn get_test_balance(state: web::Data<Arc<AppState>>, path: web::Path<String>) -> HttpResponse {
    let user = path.into_inner();
    let pubkey = state.solana.get_pubkey(&user);
    match state.solana.fetch_vault_balance(&pubkey).await {
        Ok(b) => ApiResponse::ok(b),
        Err(e) => ApiResponse::<()>::err(&e.to_string()),
    }
}

// ========== Helper Functions ==========

async fn update_db_and_broadcast(state: &web::Data<Arc<AppState>>, user: &str, tx_type: &str, amount: u64, sig: &str) {
    let pubkey = state.solana.get_pubkey(user);
    if let Ok(Some(vault)) = queries::get_vault_by_owner(&state.db.pool, &pubkey).await {
        if let Ok(b) = state.solana.fetch_vault_balance(&pubkey).await {
            let _ = queries::update_vault_balance(
                &state.db.pool,
                vault.id,
                b.total_balance as i64,
                b.locked_balance as i64,
                b.available_balance as i64,
            ).await;
            
            // Update deposited/withdrawn totals
            match tx_type {
                "deposit" => { let _ = queries::update_vault_deposited(&state.db.pool, vault.id, amount as i64).await; }
                "withdraw" => { let _ = queries::update_vault_withdrawn(&state.db.pool, vault.id, amount as i64).await; }
                _ => {}
            }
            
            // Broadcast via WebSocket
            WebSocketServer::broadcast_balance_update(
                &state.ws_sender,
                &pubkey,
                b.total_balance,
                b.locked_balance,
                b.available_balance,
            );
        }
        let _ = queries::create_transaction(&state.db.pool, vault.id, tx_type, amount as i64, sig).await;
        
        // Broadcast transaction
        WebSocketServer::broadcast_transaction(&state.ws_sender, tx_type, &pubkey, amount, sig);
        
        // Audit log
        let _ = queries::create_audit_log(
            &state.db.pool,
            Some(vault.id),
            tx_type,
            Some(&pubkey),
            Some(json!({"amount": amount, "signature": sig})),
            None,
        ).await;
    }
}
