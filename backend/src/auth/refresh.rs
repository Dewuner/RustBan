use redis::AsyncCommands;
use redis::aio::ConnectionManager;

/// refresh token 在 Redis 中的键：`refresh:{user_id}:{jti}`。
/// 白名单模式——存在即有效，删除即吊销。
fn key(user_id: &str, jti: &str) -> String {
    format!("refresh:{user_id}:{jti}")
}

/// 存储一个 refresh token（白名单），带 TTL。
pub async fn store(
    redis: &ConnectionManager,
    user_id: &str,
    jti: &str,
    ttl_seconds: u64,
) -> anyhow::Result<()> {
    let mut conn = redis.clone();
    conn.set_ex::<_, _, ()>(key(user_id, jti), "1", ttl_seconds)
        .await?;
    Ok(())
}

/// 判断 refresh token 是否仍在白名单中（未被吊销且未过期）。
pub async fn exists(
    redis: &ConnectionManager,
    user_id: &str,
    jti: &str,
) -> anyhow::Result<bool> {
    let mut conn = redis.clone();
    let n: bool = conn.exists(key(user_id, jti)).await?;
    Ok(n)
}

/// 吊销一个 refresh token（从白名单删除）。
pub async fn revoke(
    redis: &ConnectionManager,
    user_id: &str,
    jti: &str,
) -> anyhow::Result<()> {
    let mut conn = redis.clone();
    conn.del::<_, ()>(key(user_id, jti)).await?;
    Ok(())
}
