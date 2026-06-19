use uuid::Uuid;
use validator::Validate;

use crate::domain::ordering::GAP;
use crate::dto::{
    BoardDetailResponse, BoardResponse, CardResponse, CreateBoardRequest, ListResponse,
    UpdateBoardRequest,
};
use crate::error::{AppError, AppResult};
use crate::repository::boards::CreateBoard;
use crate::repository::lists::CreateList;
use crate::repository::{boards, cards, lists, outbox};
use crate::state::AppState;

use super::{event, require_member};

/// 新看板自动创建的默认列。
const DEFAULT_LIST_NAMES: &[&str] = &["待办", "进行中", "已完成"];

/// 创建看板，并在同一事务内创建 3 个默认列 + 写入 board.created 事件。
pub async fn create(
    state: &AppState,
    user_id: Uuid,
    organization_id: Uuid,
    req: CreateBoardRequest,
) -> AppResult<BoardResponse> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    require_member(&state.pg, organization_id, user_id).await?;

    let mut tx = state.pg.begin().await?;
    let max_pos = boards::max_position(&mut *tx, organization_id).await?;
    let board = boards::create(
        &mut *tx,
        CreateBoard {
            id: Uuid::now_v7(),
            organization_id,
            name: req.name,
            description: req.description,
            position: max_pos + GAP,
            created_by: user_id,
        },
    )
    .await?;

    for (i, name) in DEFAULT_LIST_NAMES.iter().enumerate() {
        lists::create(
            &mut *tx,
            CreateList {
                id: Uuid::now_v7(),
                organization_id,
                board_id: board.id,
                name: (*name).to_string(),
                position: (i as f64 + 1.0) * GAP,
            },
        )
        .await?;
    }

    let resp = BoardResponse::from(board);
    outbox::insert(
        &mut *tx,
        event(organization_id, "board", resp.id, "board.created", &resp),
    )
    .await?;
    tx.commit().await?;
    Ok(resp)
}

/// 列出组织内的看板。
pub async fn list_by_organization(
    state: &AppState,
    user_id: Uuid,
    organization_id: Uuid,
) -> AppResult<Vec<BoardResponse>> {
    require_member(&state.pg, organization_id, user_id).await?;
    let bs = boards::list_by_organization(&state.pg, organization_id).await?;
    Ok(bs.into_iter().map(BoardResponse::from).collect())
}

/// 获取看板详情（含全部列与卡片）。
pub async fn get_detail(
    state: &AppState,
    user_id: Uuid,
    board_id: Uuid,
) -> AppResult<BoardDetailResponse> {
    let board = boards::find_by_id(&state.pg, board_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, board.organization_id, user_id).await?;

    let ls = lists::list_by_board(&state.pg, board_id).await?;
    let mut list_responses = Vec::with_capacity(ls.len());
    for l in ls {
        let cs = cards::list_by_list(&state.pg, l.id).await?;
        list_responses.push(ListResponse {
            id: l.id,
            board_id: l.board_id,
            name: l.name,
            position: l.position,
            version: l.version,
            cards: cs.into_iter().map(CardResponse::from).collect(),
        });
    }
    Ok(BoardDetailResponse {
        board: BoardResponse::from(board),
        lists: list_responses,
    })
}

/// 更新看板（全量 name + description，乐观锁 + 事件）。
pub async fn update(
    state: &AppState,
    user_id: Uuid,
    board_id: Uuid,
    req: UpdateBoardRequest,
) -> AppResult<BoardResponse> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    let board = boards::find_by_id(&state.pg, board_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, board.organization_id, user_id).await?;

    let mut tx = state.pg.begin().await?;
    let updated = boards::update(
        &mut *tx,
        board_id,
        &req.name,
        req.description.as_deref(),
        req.version,
    )
    .await?
    .ok_or_else(|| AppError::Conflict("版本冲突，请刷新后重试".into()))?;
    let resp = BoardResponse::from(updated);
    outbox::insert(
        &mut *tx,
        event(
            board.organization_id,
            "board",
            resp.id,
            "board.updated",
            &resp,
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(resp)
}

/// 软删除看板 + 事件。
pub async fn delete(state: &AppState, user_id: Uuid, board_id: Uuid) -> AppResult<()> {
    let board = boards::find_by_id(&state.pg, board_id)
        .await?
        .ok_or(AppError::NotFound)?;
    require_member(&state.pg, board.organization_id, user_id).await?;

    let mut tx = state.pg.begin().await?;
    boards::soft_delete(&mut *tx, board_id).await?;
    outbox::insert(
        &mut *tx,
        event(
            board.organization_id,
            "board",
            board_id,
            "board.deleted",
            serde_json::json!({ "id": board_id }),
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
