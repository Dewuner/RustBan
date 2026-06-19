use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use rand::rngs::OsRng;

/// 用 argon2 对明文密码进行哈希。
pub fn hash(password: &str) -> anyhow::Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let hashed = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| anyhow::anyhow!("密码哈希失败: {e}"))?;
    Ok(hashed.to_string())
}

/// 校验明文密码与已存储的 argon2 哈希是否匹配。
pub fn verify(password: &str, password_hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(password_hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_and_verify_roundtrip() {
        let pw = "s3cret-password!";
        let h = hash(pw).unwrap();
        assert_ne!(h, pw);
        assert!(verify(pw, &h));
        assert!(!verify("wrong-password", &h));
    }

    #[test]
    fn hash_is_unique_per_call_due_to_random_salt() {
        let pw = "same-password";
        let h1 = hash(pw).unwrap();
        let h2 = hash(pw).unwrap();
        assert_ne!(h1, h2); // 随机盐 → 不同哈希
        assert!(verify(pw, &h1));
        assert!(verify(pw, &h2));
    }

    #[test]
    fn verify_rejects_malformed_hash() {
        assert!(!verify("any", "not-a-valid-hash"));
    }
}
