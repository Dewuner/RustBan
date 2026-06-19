mod auth;
mod config;
mod db;
mod domain;
mod dto;
mod error;
mod middleware;
mod outbox;
mod realtime;
mod repository;
mod routes;
mod service;
mod state;

use std::sync::Arc;

use axum::{Json, Router, response::IntoResponse, routing::get};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::realtime::hub::RealtimeHub;
use crate::state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let config = Arc::new(config::Config::from_env()?);

    tracing::info!("正在连接 PostgreSQL...");
    let pg = db::connect_postgres(&config.database_url).await?;
    tracing::info!("正在连接 Redis...");
    let redis = db::connect_redis(&config.redis_url).await?;

    let hub = RealtimeHub::new();
    let state = AppState {
        pg,
        redis,
        config: config.clone(),
        hub: hub.clone(),
    };

    // 启动 Outbox 投递 worker（业务事件 → Redis）
    {
        let st = state.clone();
        tokio::spawn(async move {
            outbox::dispatcher::run_dispatcher(st).await;
        });
    }

    // 启动 Redis 订阅 → WebSocket 广播
    {
        let redis_url = config.redis_url.clone();
        let hub_clone = hub.clone();
        tokio::spawn(async move {
            if let Err(e) = realtime::subscriber::run_subscriber(redis_url, hub_clone).await {
                tracing::error!("realtime subscriber 退出: {e}");
            }
        });
    }

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/v1/ws", get(realtime::ws::ws_handler))
        .nest("/api/v1/auth", routes::auth::router())
        .nest("/api/v1/organizations", routes::organizations::router())
        .nest(
            "/api/v1",
            routes::boards::router()
                .merge(routes::lists::router())
                .merge(routes::cards::router())
                .merge(routes::labels::router())
                .merge(routes::comments::router()),
        )
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&config.bind_addr).await?;
    tracing::info!("RustBan 已启动，监听 {}", config.bind_addr);
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> impl IntoResponse {
    Json(serde_json::json!({ "status": "ok" }))
}
