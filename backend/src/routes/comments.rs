use axum::extract::{Path, State};
use axum::routing::patch;
use axum::{Json, Router};
use uuid::Uuid;

use crate::dto::{CommentResponse, UpdateCommentRequest};
use crate::error::AppResult;
use crate::middleware::auth::AuthUser;
use crate::service;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/comments/{id}",
        patch(update_comment).delete(delete_comment),
    )
}

async fn update_comment(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateCommentRequest>,
) -> AppResult<Json<CommentResponse>> {
    Ok(Json(
        service::card_comments::update(&state, auth.user_id, id, req).await?,
    ))
}

async fn delete_comment(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    service::card_comments::delete(&state, auth.user_id, id).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}
