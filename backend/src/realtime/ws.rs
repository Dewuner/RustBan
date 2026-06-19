use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::response::Response;
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use uuid::Uuid;

use crate::auth::jwt;
use crate::error::AppError;
use crate::repository::organizations;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct WsParams {
    pub token: String,
}

/// WebSocket 升级端点：通过 query 参数 `?token=<access_token>` 鉴权。
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Query(params): Query<WsParams>,
) -> Result<Response, AppError> {
    let claims = jwt::verify(&params.token, &state.config.jwt_secret)
        .map_err(|_| AppError::Unauthorized)?;
    if claims.typ != jwt::TYPE_ACCESS {
        return Err(AppError::Unauthorized);
    }
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;

    // 订阅用户所属的全部组织
    let orgs = organizations::list_for_user(&state.pg, user_id).await?;
    let org_ids: Vec<Uuid> = orgs.iter().map(|o| o.id).collect();

    Ok(ws.on_upgrade(move |socket| handle_connection(socket, state, org_ids)))
}

async fn handle_connection(socket: WebSocket, state: AppState, org_ids: Vec<Uuid>) {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    for org_id in &org_ids {
        state.hub.add(*org_id, tx.clone());
    }
    tracing::info!("WebSocket 连接建立，订阅 {} 个组织", org_ids.len());

    // 将 WebSocket 拆分为发送端与接收端，以便 select! 同时双向处理
    let (mut sender, mut receiver) = socket.split();

    loop {
        tokio::select! {
            // 事件到达 → 推送给客户端
            Some(event) = rx.recv() => {
                if let Ok(json) = serde_json::to_string(&event) {
                    if sender.send(Message::Text(json.into())).await.is_err() {
                        break;
                    }
                }
            }
            // 客户端消息（心跳 / 关闭）
            msg = receiver.next() => {
                match msg {
                    Some(Ok(Message::Close(_))) | None => break,
                    _ => {}
                }
            }
        }
    }
    tracing::info!("WebSocket 连接关闭");
}
