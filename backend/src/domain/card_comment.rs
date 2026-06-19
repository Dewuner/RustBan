use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// 卡片评论。
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct CardComment {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub card_id: Uuid,
    pub author_id: Uuid,
    pub content: String,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}
