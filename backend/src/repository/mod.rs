pub mod boards;
pub mod card_assignees;
pub mod card_comments;
pub mod card_labels;
pub mod cards;
pub mod labels;
pub mod lists;
pub mod organization_members;
pub mod organizations;
pub mod outbox;
pub mod users;

use sqlx::{Executor, Postgres};

/// 事务级 advisory lock：对任意 text key 取 pg_advisory_xact_lock。
/// 用于串行化同一目标列/看板的并发排序操作，避免浮点 position 碰撞。
/// 锁随事务结束自动释放。
pub async fn advisory_xact_lock<'e, E>(executor: E, key: &str) -> sqlx::Result<()>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1::text, 0))")
        .bind(key)
        .execute(executor)
        .await?;
    Ok(())
}
