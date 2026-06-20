use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use uuid::Uuid;

use crate::dto::{
    BoardResponse, CreateBoardRequest, CreateLabelRequest, CreateOrganizationRequest,
    JoinOrganizationRequest, LabelResponse, MemberResponse, OrganizationResponse,
};
use crate::error::AppResult;
use crate::middleware::auth::AuthUser;
use crate::service;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", post(create).get(list))
        .route("/join", post(join_org))
        .route("/{id}/members", get(list_members))
        .route("/{org_id}/boards", post(create_board).get(list_boards))
        .route("/{org_id}/labels", post(create_label).get(list_labels))
}

async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateOrganizationRequest>,
) -> AppResult<Json<OrganizationResponse>> {
    Ok(Json(
        service::organizations::create(&state, auth.user_id, req).await?,
    ))
}

async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<OrganizationResponse>>> {
    Ok(Json(
        service::organizations::list_for_user(&state, auth.user_id).await?,
    ))
}

async fn join_org(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<JoinOrganizationRequest>,
) -> AppResult<Json<OrganizationResponse>> {
    Ok(Json(
        service::organizations::join_by_slug(&state, auth.user_id, &req.slug).await?,
    ))
}

async fn list_members(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<MemberResponse>>> {
    Ok(Json(
        service::organizations::list_members(&state, id, auth.user_id).await?,
    ))
}

async fn create_board(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<CreateBoardRequest>,
) -> AppResult<Json<BoardResponse>> {
    Ok(Json(
        service::boards::create(&state, auth.user_id, org_id, req).await?,
    ))
}

async fn list_boards(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(org_id): Path<Uuid>,
) -> AppResult<Json<Vec<BoardResponse>>> {
    Ok(Json(
        service::boards::list_by_organization(&state, auth.user_id, org_id).await?,
    ))
}

async fn create_label(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<CreateLabelRequest>,
) -> AppResult<Json<LabelResponse>> {
    Ok(Json(
        service::labels::create(&state, auth.user_id, org_id, req).await?,
    ))
}

async fn list_labels(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(org_id): Path<Uuid>,
) -> AppResult<Json<Vec<LabelResponse>>> {
    Ok(Json(
        service::labels::list(&state, auth.user_id, org_id).await?,
    ))
}
