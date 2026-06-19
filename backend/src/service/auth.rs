use uuid::Uuid;
use validator::Validate;

use crate::auth::{jwt, password, refresh};
use crate::domain::User;
use crate::dto::{AuthResponse, LoginRequest, RefreshRequest, RegisterRequest, UserResponse};
use crate::error::{AppError, AppResult};
use crate::repository::users;
use crate::state::AppState;

pub async fn register(state: &AppState, req: RegisterRequest) -> AppResult<AuthResponse> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    if users::find_by_email(&state.pg, &req.email).await?.is_some() {
        return Err(AppError::Conflict("该邮箱已被注册".into()));
    }

    let hash = password::hash(&req.password)?;
    let user = users::create(
        &state.pg,
        users::CreateUser {
            id: Uuid::now_v7(),
            email: req.email,
            password_hash: hash,
            name: req.name,
        },
    )
    .await?;

    issue_tokens(state, user).await
}

pub async fn login(state: &AppState, req: LoginRequest) -> AppResult<AuthResponse> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    let user = users::find_by_email(&state.pg, &req.email)
        .await?
        .ok_or(AppError::Unauthorized)?;

    if !password::verify(&req.password, &user.password_hash) {
        return Err(AppError::Unauthorized);
    }
    if user.status != "active" {
        return Err(AppError::Forbidden);
    }

    issue_tokens(state, user).await
}

pub async fn refresh(state: &AppState, req: RefreshRequest) -> AppResult<AuthResponse> {
    let claims = jwt::verify(&req.refresh_token, &state.config.jwt_secret)
        .map_err(|_| AppError::Unauthorized)?;
    if claims.typ != jwt::TYPE_REFRESH {
        return Err(AppError::Unauthorized);
    }

    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;
    if !refresh::exists(&state.redis, &claims.sub, &claims.jti).await? {
        return Err(AppError::Unauthorized);
    }
    let user = users::find_by_id(&state.pg, user_id)
        .await?
        .ok_or(AppError::Unauthorized)?;

    // refresh 轮换：吊销旧 refresh，签发新的 token 对
    refresh::revoke(&state.redis, &claims.sub, &claims.jti).await?;
    issue_tokens(state, user).await
}

pub async fn logout(state: &AppState, refresh_token: &str) -> AppResult<()> {
    let claims =
        jwt::verify(refresh_token, &state.config.jwt_secret).map_err(|_| AppError::Unauthorized)?;
    if claims.typ != jwt::TYPE_REFRESH {
        return Err(AppError::Unauthorized);
    }
    refresh::revoke(&state.redis, &claims.sub, &claims.jti).await?;
    Ok(())
}

/// 签发 access + refresh token 对，并将 refresh 写入 Redis 白名单。
async fn issue_tokens(state: &AppState, user: User) -> AppResult<AuthResponse> {
    let cfg = &state.config;
    let access = jwt::sign(
        user.id,
        jwt::TYPE_ACCESS,
        &cfg.jwt_secret,
        cfg.jwt_access_ttl_seconds,
    )?;
    let refresh_token = jwt::sign(
        user.id,
        jwt::TYPE_REFRESH,
        &cfg.jwt_secret,
        cfg.jwt_refresh_ttl_seconds,
    )?;

    refresh::store(
        &state.redis,
        &user.id.to_string(),
        &refresh_token.jti,
        cfg.jwt_refresh_ttl_seconds as u64,
    )
    .await?;

    Ok(AuthResponse {
        access_token: access.token,
        refresh_token: refresh_token.token,
        expires_in: cfg.jwt_access_ttl_seconds,
        user: UserResponse::from(user),
    })
}
