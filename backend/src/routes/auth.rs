use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};

use crate::dto::{AuthResponse, LoginRequest, RefreshRequest, RegisterRequest, UserResponse};
use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::repository::users;
use crate::service;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/refresh", post(refresh))
        .route("/logout", post(logout))
        .route("/me", get(me))
}

async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> AppResult<Json<AuthResponse>> {
    Ok(Json(service::auth::register(&state, req).await?))
}

async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    Ok(Json(service::auth::login(&state, req).await?))
}

async fn refresh(
    State(state): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> AppResult<Json<AuthResponse>> {
    Ok(Json(service::auth::refresh(&state, req).await?))
}

async fn logout(
    State(state): State<AppState>,
    _auth: AuthUser,
    Json(req): Json<RefreshRequest>,
) -> AppResult<Json<serde_json::Value>> {
    service::auth::logout(&state, &req.refresh_token).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

async fn me(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<UserResponse>> {
    let user = users::find_by_id(&state.pg, auth.user_id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(UserResponse::from(user)))
}
