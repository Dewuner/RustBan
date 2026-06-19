use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use uuid::Uuid;

use crate::dto::{BoardDetailResponse, BoardResponse, UpdateBoardRequest};
use crate::error::AppResult;
use crate::middleware::auth::AuthUser;
use crate::service;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/boards/{id}",
        get(get_board).patch(update_board).delete(delete_board),
    )
}

async fn get_board(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<BoardDetailResponse>> {
    Ok(Json(
        service::boards::get_detail(&state, auth.user_id, id).await?,
    ))
}

async fn update_board(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateBoardRequest>,
) -> AppResult<Json<BoardResponse>> {
    Ok(Json(
        service::boards::update(&state, auth.user_id, id, req).await?,
    ))
}

async fn delete_board(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    service::boards::delete(&state, auth.user_id, id).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}
