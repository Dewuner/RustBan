use std::sync::Arc;

use crate::config::Config;
use crate::realtime::hub::RealtimeHub;

/// 贯穿整个应用的共享状态，通过 Axum 的 `State` 提取器注入到各 handler。
#[derive(Clone)]
pub struct AppState {
    pub pg: sqlx::PgPool,
    pub redis: redis::aio::ConnectionManager,
    pub config: Arc<Config>,
    pub hub: RealtimeHub,
}
