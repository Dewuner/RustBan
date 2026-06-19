pub mod auth;
pub mod boards;
pub mod card_assignees;
pub mod card_comments;
pub mod card_labels;
pub mod cards;
pub mod labels;
pub mod lists;
pub mod organizations;

use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::repository::{organization_members, outbox};

/// 校验用户是否为指定组织的成员，否则返回 Forbidden。
pub async fn require_member(
    pool: &PgPool,
    organization_id: Uuid,
    user_id: Uuid,
) -> AppResult<()> {
    let member = organization_members::find_by_org_and_user(pool, organization_id, user_id).await?;
    if member.is_none() {
        return Err(AppError::Forbidden);
    }
    Ok(())
}

/// 构造一个 outbox 事件。payload 序列化失败时退化为 Null（不影响事务）。
pub fn event(
    organization_id: Uuid,
    aggregate_type: &'static str,
    aggregate_id: Uuid,
    event_type: &'static str,
    payload: impl Serialize,
) -> outbox::NewEvent {
    outbox::NewEvent {
        organization_id,
        aggregate_type,
        aggregate_id,
        event_type,
        payload: serde_json::to_value(payload).unwrap_or_default(),
    }
}
