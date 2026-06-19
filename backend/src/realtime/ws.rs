use std::time::Duration;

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

/// 每条连接的事件缓冲上限：超过即视为慢客户端，广播时踢出，避免 OOM。
const WS_CHANNEL_CAP: usize = 256;
/// 心跳间隔：短于常见 LB/代理的空闲超时（通常 60s），防止连接被静默掐断。
const WS_HEARTBEAT_SECS: u64 = 25;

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
    let claims =
        jwt::verify(&params.token, &state.config.jwt_secret).map_err(|_| AppError::Unauthorized)?;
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
    let (tx, mut rx) = tokio::sync::mpsc::channel(WS_CHANNEL_CAP);
    let conn_id = Uuid::now_v7();
    for org_id in &org_ids {
        state.hub.add(*org_id, conn_id, tx.clone());
    }
    tracing::info!("WebSocket 连接建立，订阅 {} 个组织", org_ids.len());

    // 将 WebSocket 拆分为发送端与接收端，以便 select! 同时双向处理
    let (mut sender, mut receiver) = socket.split();
    let mut heartbeat = tokio::time::interval(Duration::from_secs(WS_HEARTBEAT_SECS));
    // 跳过 interval 立即触发的首次 tick，避免连接刚建立就发 Ping。
    heartbeat.tick().await;

    loop {
        tokio::select! {
            // 事件到达 → 推送给客户端
            Some(event) = rx.recv() => {
                match serde_json::to_string(event.as_ref()) {
                    Ok(json) => {
                        if sender.send(Message::Text(json.into())).await.is_err() {
                            break;
                        }
                    }
                    Err(e) => tracing::error!("WS 事件序列化失败: {e}"),
                }
            }
            // 客户端消息（心跳 / 关闭）
            msg = receiver.next() => {
                match msg {
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                    Some(Ok(Message::Ping(p))) => {
                        if sender.send(Message::Pong(p)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(_)) => {}
                }
            }
            // 周期心跳，保持连接活跃，防止被中间代理/LB 静默掐断
            _ = heartbeat.tick() => {
                if sender.send(Message::Ping(Vec::<u8>::new().into())).await.is_err() {
                    break;
                }
            }
        }
    }

    // 连接结束：从所有订阅的 org 移除本连接的 sender，立即回收
    for org_id in &org_ids {
        state.hub.remove(*org_id, conn_id);
    }
    tracing::info!("WebSocket 连接关闭");
}
