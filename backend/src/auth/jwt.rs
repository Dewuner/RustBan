use chrono::Utc;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const TYPE_ACCESS: &str = "access";
pub const TYPE_REFRESH: &str = "refresh";

/// JWT 载荷。`typ` 区分 access / refresh，`jti` 用于 refresh 在 Redis 中的白名单。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
    pub iat: usize,
    pub jti: String,
    pub typ: String,
}

pub struct SignedToken {
    pub token: String,
    pub jti: String,
}

/// 签发一个 JWT（access 或 refresh，由 `typ` 决定）。
pub fn sign(
    user_id: Uuid,
    typ: &str,
    secret: &str,
    ttl_seconds: i64,
) -> anyhow::Result<SignedToken> {
    let now = Utc::now();
    let exp = now + chrono::TimeDelta::seconds(ttl_seconds);
    let jti = Uuid::now_v7().to_string();
    let claims = Claims {
        sub: user_id.to_string(),
        exp: exp.timestamp() as usize,
        iat: now.timestamp() as usize,
        jti: jti.clone(),
        typ: typ.to_string(),
    };
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )?;
    Ok(SignedToken { token, jti })
}

/// 校验并解析 JWT 载荷。
pub fn verify(token: &str, secret: &str) -> anyhow::Result<Claims> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )?;
    Ok(data.claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_and_verify_access_roundtrip() {
        let uid = Uuid::now_v7();
        let signed = sign(uid, TYPE_ACCESS, "top-secret", 60).unwrap();
        let claims = verify(&signed.token, "top-secret").unwrap();
        assert_eq!(claims.sub, uid.to_string());
        assert_eq!(claims.typ, TYPE_ACCESS);
    }

    #[test]
    fn verify_rejects_wrong_secret() {
        let uid = Uuid::now_v7();
        let signed = sign(uid, TYPE_ACCESS, "secret", 60).unwrap();
        assert!(verify(&signed.token, "different-secret").is_err());
    }

    #[test]
    fn typ_distinguishes_access_and_refresh() {
        let uid = Uuid::now_v7();
        let access = sign(uid, TYPE_ACCESS, "s", 60).unwrap();
        let refresh = sign(uid, TYPE_REFRESH, "s", 600).unwrap();
        assert_eq!(verify(&access.token, "s").unwrap().typ, TYPE_ACCESS);
        assert_eq!(verify(&refresh.token, "s").unwrap().typ, TYPE_REFRESH);
    }

    #[test]
    fn verify_rejects_garbage_token() {
        assert!(verify("not.a.jwt", "s").is_err());
    }
}
