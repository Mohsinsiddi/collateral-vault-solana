use actix::{Actor, StreamHandler, Handler, Message, AsyncContext, ActorContext};
use actix_web::{web, HttpRequest, HttpResponse, Error};
use actix_web_actors::ws;
use log::info;
use std::sync::Arc;
use tokio::sync::broadcast;
use crate::AppState;

/// WebSocket message types
#[derive(Clone, Debug)]
pub struct WsMessage(pub String);

impl Message for WsMessage {
    type Result = ();
}

/// WebSocket actor
pub struct VaultWebSocket {
    ws_receiver: Option<broadcast::Receiver<String>>,
}

impl VaultWebSocket {
    pub fn new(sender: &broadcast::Sender<String>) -> Self {
        Self {
            ws_receiver: Some(sender.subscribe()),
        }
    }
}

impl Actor for VaultWebSocket {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, ctx: &mut Self::Context) {
        info!("WebSocket client connected");
        
        // Subscribe to broadcast messages
        if let Some(mut rx) = self.ws_receiver.take() {
            let addr = ctx.address();
            actix::spawn(async move {
                while let Ok(msg) = rx.recv().await {
                    addr.do_send(WsMessage(msg));
                }
            });
        }
    }

    fn stopped(&mut self, _ctx: &mut Self::Context) {
        info!("WebSocket client disconnected");
    }
}

impl Handler<WsMessage> for VaultWebSocket {
    type Result = ();

    fn handle(&mut self, msg: WsMessage, ctx: &mut Self::Context) {
        ctx.text(msg.0);
    }
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for VaultWebSocket {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Ping(msg)) => ctx.pong(&msg),
            Ok(ws::Message::Pong(_)) => {}
            Ok(ws::Message::Text(text)) => {
                info!("WebSocket received: {}", text);
                // Echo back for now
                ctx.text(text);
            }
            Ok(ws::Message::Binary(_)) => {}
            Ok(ws::Message::Close(reason)) => {
                ctx.close(reason);
                ctx.stop();
            }
            _ => ctx.stop(),
        }
    }
}

/// WebSocket endpoint
async fn ws_handler(
    req: HttpRequest,
    stream: web::Payload,
    state: web::Data<Arc<AppState>>,
) -> Result<HttpResponse, Error> {
    ws::start(VaultWebSocket::new(&state.ws_sender), &req, stream)
}

/// Configure WebSocket routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/ws", web::get().to(ws_handler));
}

/// WebSocket server helper
pub struct WebSocketServer;

impl WebSocketServer {
    pub fn broadcast_balance_update(sender: &broadcast::Sender<String>, owner: &str, total: u64, locked: u64, available: u64) {
        let msg = serde_json::json!({
            "type": "balance_update",
            "data": {
                "owner": owner,
                "total_balance": total,
                "locked_balance": locked,
                "available_balance": available
            }
        }).to_string();
        let _ = sender.send(msg);
    }

    pub fn broadcast_transaction(sender: &broadcast::Sender<String>, tx_type: &str, owner: &str, amount: u64, signature: &str) {
        let msg = serde_json::json!({
            "type": "transaction",
            "data": {
                "tx_type": tx_type,
                "owner": owner,
                "amount": amount,
                "signature": signature
            }
        }).to_string();
        let _ = sender.send(msg);
    }
}
