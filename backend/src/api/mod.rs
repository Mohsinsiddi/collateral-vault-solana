use actix_web::{web, HttpRequest, HttpResponse};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use log::info;
use serde_json::json;
use crate::AppState;
use crate::db::queries;
use crate::websocket::WebSocketServer;
use actix_web::http::header::ContentType;

pub fn configure(cfg: &mut web::ServiceConfig) {
    // Production API endpoints (as per assignment)
    cfg.route("/", web::get().to(dashboard))
    .service(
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

/// GET / - Dashboard HTML
async fn dashboard() -> HttpResponse {
    let html = r##"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Collateral Vault Dashboard</title>
    <style>
        * { margin: 0; padding: 0; box-sizing: border-box; }
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            background: linear-gradient(135deg, #1a1a2e 0%, #16213e 100%);
            min-height: 100vh;
            color: #fff;
        }
        .container { max-width: 1400px; margin: 0 auto; padding: 20px; }
        header {
            text-align: center;
            padding: 30px 0;
            border-bottom: 1px solid rgba(255,255,255,0.1);
            margin-bottom: 30px;
        }
        header h1 {
            font-size: 2.5rem;
            background: linear-gradient(90deg, #00d4ff, #7b2cbf);
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            margin-bottom: 10px;
        }
        header p { color: #888; font-size: 1.1rem; }
        .status-bar { display: flex; gap: 10px; justify-content: center; margin-top: 15px; }
        .status-badge {
            padding: 5px 15px;
            border-radius: 20px;
            font-size: 0.85rem;
            display: flex;
            align-items: center;
            gap: 5px;
        }
        .status-badge.connected { background: rgba(0, 255, 136, 0.2); color: #00ff88; }
        .status-badge.disconnected { background: rgba(255, 68, 68, 0.2); color: #ff4444; }
        .dot { width: 8px; height: 8px; border-radius: 50%; animation: pulse 2s infinite; }
        .dot.green { background: #00ff88; }
        .dot.red { background: #ff4444; }
        @keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.5; } }
        .stats-grid {
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
            gap: 20px;
            margin-bottom: 30px;
        }
        .stat-card {
            background: rgba(255,255,255,0.05);
            border: 1px solid rgba(255,255,255,0.1);
            border-radius: 16px;
            padding: 25px;
            text-align: center;
            transition: transform 0.3s, box-shadow 0.3s;
        }
        .stat-card:hover {
            transform: translateY(-5px);
            box-shadow: 0 10px 40px rgba(0,212,255,0.2);
        }
        .stat-card h3 { color: #888; font-size: 0.9rem; text-transform: uppercase; letter-spacing: 1px; margin-bottom: 10px; }
        .stat-card .value {
            font-size: 2.5rem;
            font-weight: 700;
            background: linear-gradient(90deg, #00d4ff, #7b2cbf);
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
        }
        .stat-card .unit { font-size: 1rem; color: #888; margin-left: 5px; }
        .section {
            background: rgba(255,255,255,0.05);
            border: 1px solid rgba(255,255,255,0.1);
            border-radius: 16px;
            padding: 25px;
            margin-bottom: 30px;
        }
        .section h2 {
            font-size: 1.3rem;
            margin-bottom: 20px;
            display: flex;
            align-items: center;
            gap: 10px;
        }
        .section h2::before {
            content: '';
            width: 4px;
            height: 24px;
            background: linear-gradient(180deg, #00d4ff, #7b2cbf);
            border-radius: 2px;
        }
        .search-box { display: flex; gap: 10px; margin-bottom: 20px; }
        .search-box input {
            flex: 1;
            padding: 15px 20px;
            border: 1px solid rgba(255,255,255,0.2);
            border-radius: 10px;
            background: rgba(0,0,0,0.3);
            color: #fff;
            font-size: 1rem;
            outline: none;
        }
        .search-box input:focus { border-color: #00d4ff; }
        .search-box input::placeholder { color: #666; }
        .btn {
            padding: 15px 30px;
            border: none;
            border-radius: 10px;
            font-size: 1rem;
            font-weight: 600;
            cursor: pointer;
            transition: all 0.3s;
        }
        .btn-primary { background: linear-gradient(90deg, #00d4ff, #7b2cbf); color: #fff; }
        .btn-primary:hover { transform: scale(1.05); box-shadow: 0 5px 20px rgba(0,212,255,0.4); }
        .btn-secondary { background: rgba(255,255,255,0.1); color: #fff; border: 1px solid rgba(255,255,255,0.2); }
        .btn-secondary:hover { background: rgba(255,255,255,0.2); }
        table { width: 100%; border-collapse: collapse; }
        th, td { padding: 15px; text-align: left; border-bottom: 1px solid rgba(255,255,255,0.1); }
        th { color: #888; font-weight: 600; text-transform: uppercase; font-size: 0.8rem; letter-spacing: 1px; }
        td { font-family: 'Monaco', 'Menlo', monospace; font-size: 0.9rem; }
        .address { color: #00d4ff; cursor: pointer; }
        .address:hover { text-decoration: underline; }
        .amount { color: #00ff88; font-weight: 600; }
        .amount.locked { color: #ff9800; }
        .tx-type { padding: 5px 12px; border-radius: 20px; font-size: 0.8rem; font-weight: 600; }
        .tx-type.deposit { background: rgba(0,255,136,0.2); color: #00ff88; }
        .tx-type.withdraw { background: rgba(255,68,68,0.2); color: #ff4444; }
        .tx-type.lock { background: rgba(255,152,0,0.2); color: #ff9800; }
        .tx-type.unlock { background: rgba(0,212,255,0.2); color: #00d4ff; }
        .vault-details { display: none; background: rgba(0,0,0,0.3); border-radius: 12px; padding: 20px; margin-top: 20px; }
        .vault-details.active { display: block; }
        .vault-details h3 { margin-bottom: 15px; color: #00d4ff; }
        .detail-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 15px; }
        .detail-item { background: rgba(255,255,255,0.05); padding: 15px; border-radius: 8px; }
        .detail-item label { display: block; color: #888; font-size: 0.8rem; margin-bottom: 5px; }
        .detail-item span { font-size: 1.2rem; font-weight: 600; }
        .ws-feed { max-height: 200px; overflow-y: auto; background: rgba(0,0,0,0.3); border-radius: 8px; padding: 15px; }
        .ws-message { padding: 8px 12px; margin-bottom: 8px; border-radius: 6px; font-family: monospace; font-size: 0.85rem; animation: fadeIn 0.3s; }
        .ws-message.balance_update { background: rgba(0,212,255,0.1); border-left: 3px solid #00d4ff; }
        .ws-message.transaction { background: rgba(0,255,136,0.1); border-left: 3px solid #00ff88; }
        .ws-message.tvl_update { background: rgba(123,44,191,0.1); border-left: 3px solid #7b2cbf; }
        @keyframes fadeIn { from { opacity: 0; transform: translateY(-10px); } to { opacity: 1; transform: translateY(0); } }
        .empty-state { text-align: center; padding: 40px; color: #666; }
        footer { text-align: center; padding: 30px; color: #666; border-top: 1px solid rgba(255,255,255,0.1); margin-top: 30px; }
        footer a { color: #00d4ff; text-decoration: none; }
        .copy-btn { background: none; border: none; color: #888; cursor: pointer; padding: 5px; margin-left: 5px; }
        .copy-btn:hover { color: #00d4ff; }
        #modal { display:none; position:fixed; top:0; left:0; right:0; bottom:0; background:rgba(0,0,0,0.8); z-index:1000; padding:50px; }
        .modal-content { max-width:800px; margin:0 auto; background:#1a1a2e; border-radius:16px; padding:30px; max-height:80vh; overflow:auto; }
    </style>
</head>
<body>
    <div class="container">
        <header>
            <h1>🔐 Collateral Vault</h1>
            <p>Decentralized Perpetual Futures Exchange - Vault Management System</p>
            <div class="status-bar">
                <div class="status-badge" id="solana-status"><div class="dot red"></div><span>Solana: Checking...</span></div>
                <div class="status-badge" id="db-status"><div class="dot red"></div><span>Database: Checking...</span></div>
                <div class="status-badge" id="ws-status"><div class="dot red"></div><span>WebSocket: Disconnected</span></div>
            </div>
        </header>
        <div class="stats-grid">
            <div class="stat-card"><h3>Total Value Locked</h3><div><span class="value" id="tvl">0</span><span class="unit">USDT</span></div></div>
            <div class="stat-card"><h3>Active Vaults</h3><div><span class="value" id="vault-count">0</span></div></div>
            <div class="stat-card"><h3>Total Transactions</h3><div><span class="value" id="tx-count">0</span></div></div>
            <div class="stat-card"><h3>Program ID</h3><div style="font-size: 0.7rem; color: #00d4ff; word-break: break-all;" id="program-id">Loading...</div></div>
        </div>
        <div class="section">
            <h2>🔍 Search Vault by Address</h2>
            <div class="search-box">
                <input type="text" id="search-address" placeholder="Enter wallet address (e.g., FZEdBh...)" />
                <button class="btn btn-primary" onclick="searchVault()">Search</button>
            </div>
            <div class="vault-details" id="vault-details">
                <h3>Vault Details</h3>
                <div class="detail-grid">
                    <div class="detail-item"><label>Owner</label><span id="detail-owner">-</span></div>
                    <div class="detail-item"><label>Total Balance</label><span id="detail-total" class="amount">-</span></div>
                    <div class="detail-item"><label>Locked Balance</label><span id="detail-locked" class="amount locked">-</span></div>
                    <div class="detail-item"><label>Available Balance</label><span id="detail-available" class="amount">-</span></div>
                </div>
                <div style="margin-top: 20px;">
                    <h4 style="margin-bottom: 10px; color: #888;">Recent Transactions</h4>
                    <table id="vault-transactions"><thead><tr><th>Type</th><th>Amount</th><th>Signature</th><th>Time</th></tr></thead><tbody></tbody></table>
                </div>
            </div>
        </div>
        <div class="section">
            <h2>📊 All Vaults (Database)</h2>
            <table id="vaults-table">
                <thead><tr><th>Owner</th><th>Total Balance</th><th>Locked</th><th>Available</th><th>Deposited</th><th>Withdrawn</th><th>Created</th></tr></thead>
                <tbody id="vaults-body"><tr><td colspan="7" class="empty-state">Loading vaults...</td></tr></tbody>
            </table>
        </div>
        <div class="section">
            <h2>📡 Real-time WebSocket Updates</h2>
            <div class="ws-feed" id="ws-feed"><div class="empty-state">Waiting for WebSocket connection...</div></div>
        </div>
        <div class="section">
            <h2>🔗 API Endpoints</h2>
            <table>
                <thead><tr><th>Method</th><th>Endpoint</th><th>Description</th><th>Action</th></tr></thead>
                <tbody>
                    <tr><td><span class="tx-type deposit">GET</span></td><td>/api/health</td><td>Health check</td><td><button class="btn btn-secondary" onclick="testEndpoint('/api/health')">Test</button></td></tr>
                    <tr><td><span class="tx-type deposit">GET</span></td><td>/api/vaults</td><td>List all vaults (DB)</td><td><button class="btn btn-secondary" onclick="testEndpoint('/api/vaults')">Test</button></td></tr>
                    <tr><td><span class="tx-type deposit">GET</span></td><td>/vault/tvl</td><td>Total Value Locked</td><td><button class="btn btn-secondary" onclick="testEndpoint('/vault/tvl')">Test</button></td></tr>
                    <tr><td><span class="tx-type deposit">GET</span></td><td>/vault/balance/:user</td><td>Get vault balance (on-chain)</td><td><button class="btn btn-secondary" onclick="promptAndTest('/vault/balance/')">Test</button></td></tr>
                    <tr><td><span class="tx-type deposit">GET</span></td><td>/vault/transactions/:user</td><td>Transaction history (DB)</td><td><button class="btn btn-secondary" onclick="promptAndTest('/vault/transactions/')">Test</button></td></tr>
                </tbody>
            </table>
        </div>
        <footer>
            <p>Collateral Vault Management System | Solana + Anchor + Rust</p>
            <p style="margin-top: 10px;"><a href="/api/health" target="_blank">API Health</a> • <a href="/api/vaults" target="_blank">Vaults JSON</a> • <a href="/vault/tvl" target="_blank">TVL JSON</a></p>
        </footer>
    </div>
    <div id="modal"><div class="modal-content"><div style="display:flex; justify-content:space-between; margin-bottom:20px;"><h3 id="modal-title">API Response</h3><button onclick="closeModal()" style="background:none; border:none; color:#fff; font-size:1.5rem; cursor:pointer;">&times;</button></div><pre id="modal-content" style="background:#000; padding:20px; border-radius:8px; overflow:auto; font-size:0.9rem; color:#00ff88;"></pre></div></div>
    <script>
        let ws = null;
        document.addEventListener('DOMContentLoaded', () => { checkHealth(); loadVaults(); loadTVL(); connectWebSocket(); setInterval(() => { loadVaults(); loadTVL(); }, 30000); });
        async function checkHealth() {
            try {
                const res = await fetch('/api/health');
                const data = await res.json();
                if (data.success && data.data) {
                    const solanaEl = document.getElementById('solana-status');
                    solanaEl.className = data.data.solana_connected ? 'status-badge connected' : 'status-badge disconnected';
                    solanaEl.innerHTML = '<div class="dot ' + (data.data.solana_connected ? 'green' : 'red') + '"></div><span>Solana: ' + (data.data.solana_connected ? 'Connected' : 'Disconnected') + '</span>';
                    const dbEl = document.getElementById('db-status');
                    dbEl.className = data.data.db_connected ? 'status-badge connected' : 'status-badge disconnected';
                    dbEl.innerHTML = '<div class="dot ' + (data.data.db_connected ? 'green' : 'red') + '"></div><span>Database: ' + (data.data.db_connected ? 'Connected' : 'Disconnected') + '</span>';
                    document.getElementById('program-id').textContent = data.data.program_id;
                }
            } catch (e) { console.error('Health check failed:', e); }
        }
        async function loadVaults() {
            try {
                const res = await fetch('/api/vaults');
                const data = await res.json();
                if (data.success && data.data) {
                    document.getElementById('vault-count').textContent = data.data.length;
                    renderVaultsTable(data.data);
                }
            } catch (e) { console.error('Failed to load vaults:', e); }
        }
        async function loadTVL() {
            try {
                const res = await fetch('/vault/tvl');
                const data = await res.json();
                if (data.success && data.data) {
                    document.getElementById('tvl').textContent = (data.data.total_tvl / 1000000).toFixed(2);
                }
            } catch (e) { console.error('Failed to load TVL:', e); }
        }
        function renderVaultsTable(vaults) {
            const tbody = document.getElementById('vaults-body');
            if (vaults.length === 0) { tbody.innerHTML = '<tr><td colspan="7" class="empty-state">No vaults found</td></tr>'; return; }
            tbody.innerHTML = vaults.map(v => '<tr><td><span class="address" onclick="searchByAddress(\'' + v.owner + '\')">' + truncateAddress(v.owner) + '</span><button class="copy-btn" onclick="copyToClipboard(\'' + v.owner + '\')">📋</button></td><td class="amount">' + formatAmount(v.total_balance) + ' USDT</td><td class="amount locked">' + formatAmount(v.locked_balance) + ' USDT</td><td class="amount">' + formatAmount(v.available_balance) + ' USDT</td><td>' + formatAmount(v.total_deposited) + ' USDT</td><td>' + formatAmount(v.total_withdrawn) + ' USDT</td><td>' + formatDate(v.created_at) + '</td></tr>').join('');
        }
        async function searchVault() {
            const address = document.getElementById('search-address').value.trim();
            if (!address) { alert('Please enter an address'); return; }
            searchByAddress(address);
        }
        async function searchByAddress(address) {
            document.getElementById('search-address').value = address;
            try {
                const balanceRes = await fetch('/vault/balance/' + address);
                const balanceData = await balanceRes.json();
                const detailsDiv = document.getElementById('vault-details');
                if (balanceData.success && balanceData.data) {
                    const b = balanceData.data;
                    document.getElementById('detail-owner').textContent = truncateAddress(b.owner);
                    document.getElementById('detail-total').textContent = formatAmount(b.total_balance) + ' USDT';
                    document.getElementById('detail-locked').textContent = formatAmount(b.locked_balance) + ' USDT';
                    document.getElementById('detail-available').textContent = formatAmount(b.available_balance) + ' USDT';
                    detailsDiv.classList.add('active');
                    loadTransactions(address);
                } else {
                    document.getElementById('detail-owner').textContent = truncateAddress(address);
                    document.getElementById('detail-total').textContent = 'Not Found';
                    document.getElementById('detail-locked').textContent = '-';
                    document.getElementById('detail-available').textContent = '-';
                    detailsDiv.classList.add('active');
                    document.querySelector('#vault-transactions tbody').innerHTML = '<tr><td colspan="4" class="empty-state">No vault found on-chain</td></tr>';
                }
            } catch (e) { console.error('Search failed:', e); alert('Failed to search vault'); }
        }
        async function loadTransactions(address) {
            try {
                const res = await fetch('/vault/transactions/' + address);
                const data = await res.json();
                const tbody = document.querySelector('#vault-transactions tbody');
                if (data.success && data.data && data.data.length > 0) {
                    document.getElementById('tx-count').textContent = data.data.length;
                    tbody.innerHTML = data.data.slice(0, 10).map(tx => '<tr><td><span class="tx-type ' + tx.tx_type + '">' + tx.tx_type + '</span></td><td class="amount">' + formatAmount(tx.amount) + ' USDT</td><td><span class="address">' + truncateAddress(tx.signature) + '</span></td><td>' + formatDate(tx.created_at) + '</td></tr>').join('');
                } else { tbody.innerHTML = '<tr><td colspan="4" class="empty-state">No transactions in database</td></tr>'; }
            } catch (e) { console.error('Failed to load transactions:', e); }
        }
        function connectWebSocket() {
            const wsUrl = 'ws://' + window.location.host + '/ws';
            ws = new WebSocket(wsUrl);
            ws.onopen = () => {
                const wsEl = document.getElementById('ws-status');
                wsEl.className = 'status-badge connected';
                wsEl.innerHTML = '<div class="dot green"></div><span>WebSocket: Connected</span>';
                document.getElementById('ws-feed').innerHTML = '';
                addWsMessage('Connected to WebSocket', 'system');
            };
            ws.onmessage = (event) => {
                try {
                    const data = JSON.parse(event.data);
                    addWsMessage(JSON.stringify(data, null, 2), data.type);
                    if (data.type === 'tvl_update') { document.getElementById('tvl').textContent = (data.data.total_tvl / 1000000).toFixed(2); document.getElementById('vault-count').textContent = data.data.vault_count; }
                    if (data.type === 'balance_update' || data.type === 'transaction') { loadVaults(); }
                } catch (e) { addWsMessage(event.data, 'unknown'); }
            };
            ws.onclose = () => {
                const wsEl = document.getElementById('ws-status');
                wsEl.className = 'status-badge disconnected';
                wsEl.innerHTML = '<div class="dot red"></div><span>WebSocket: Disconnected</span>';
                setTimeout(connectWebSocket, 3000);
            };
        }
        function addWsMessage(message, type) {
            const feed = document.getElementById('ws-feed');
            const div = document.createElement('div');
            div.className = 'ws-message ' + type;
            div.innerHTML = '<strong>' + new Date().toLocaleTimeString() + '</strong> - ' + type + '<br><code>' + message + '</code>';
            feed.insertBefore(div, feed.firstChild);
            while (feed.children.length > 20) { feed.removeChild(feed.lastChild); }
        }
        async function testEndpoint(endpoint) {
            try { const res = await fetch(endpoint); const data = await res.json(); showModal('GET ' + endpoint, JSON.stringify(data, null, 2)); }
            catch (e) { showModal('GET ' + endpoint, 'Error: ' + e.message); }
        }
        function promptAndTest(baseEndpoint) { const address = prompt('Enter wallet address:'); if (address) { testEndpoint(baseEndpoint + address); } }
        function showModal(title, content) { document.getElementById('modal-title').textContent = title; document.getElementById('modal-content').textContent = content; document.getElementById('modal').style.display = 'block'; }
        function closeModal() { document.getElementById('modal').style.display = 'none'; }
        function truncateAddress(addr) { if (!addr) return '-'; if (addr.length <= 12) return addr; return addr.slice(0, 6) + '...' + addr.slice(-4); }
        function formatAmount(lamports) { return (lamports / 1000000).toFixed(2); }
        function formatDate(dateStr) { const date = new Date(dateStr); return date.toLocaleDateString() + ' ' + date.toLocaleTimeString(); }
        function copyToClipboard(text) { navigator.clipboard.writeText(text); alert('Copied!'); }
        document.addEventListener('keydown', (e) => { if (e.key === 'Escape') closeModal(); });
    </script>
</body>
</html>"##;
    
    HttpResponse::Ok()
        .content_type(ContentType::html())
        .body(html)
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
