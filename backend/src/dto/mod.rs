use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

// ===================== Auth =====================

#[derive(Debug, Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(email)]
    pub email: String,
    #[validate(length(min = 8, max = 128))]
    pub password: String,
    #[validate(length(min = 1, max = 100))]
    pub name: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(email)]
    pub email: String,
    #[validate(length(min = 1))]
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
    pub user: UserResponse,
}

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

impl From<crate::domain::User> for UserResponse {
    fn from(u: crate::domain::User) -> Self {
        Self {
            id: u.id,
            email: u.email,
            name: u.name,
            avatar_url: u.avatar_url,
            status: u.status,
            created_at: u.created_at,
        }
    }
}

// ===================== Organization =====================

#[derive(Debug, Deserialize, Validate)]
pub struct CreateOrganizationRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(length(min = 1, max = 50))]
    pub slug: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct JoinOrganizationRequest {
    #[validate(length(min = 1, max = 50))]
    pub slug: String,
}

#[derive(Debug, Serialize)]
pub struct OrganizationResponse {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub owner_id: Uuid,
    pub created_at: DateTime<Utc>,
}

impl From<crate::domain::Organization> for OrganizationResponse {
    fn from(o: crate::domain::Organization) -> Self {
        Self {
            id: o.id,
            name: o.name,
            slug: o.slug,
            owner_id: o.owner_id,
            created_at: o.created_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct MemberResponse {
    pub id: Uuid,
    pub user_id: Uuid,
    pub role: String,
    pub joined_at: DateTime<Utc>,
    pub name: String,
    pub email: String,
    pub avatar_url: Option<String>,
}

impl From<crate::repository::organization_members::MemberWithUser> for MemberResponse {
    fn from(m: crate::repository::organization_members::MemberWithUser) -> Self {
        Self {
            id: m.id,
            user_id: m.user_id,
            role: m.role,
            joined_at: m.joined_at,
            name: m.name,
            email: m.email,
            avatar_url: m.avatar_url,
        }
    }
}

// ===================== Board =====================

#[derive(Debug, Deserialize, Validate)]
pub struct CreateBoardRequest {
    #[validate(length(min = 1, max = 200))]
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateBoardRequest {
    #[validate(length(min = 1, max = 200))]
    pub name: String,
    pub description: Option<String>,
    pub version: i32,
}

#[derive(Debug, Serialize)]
pub struct BoardResponse {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub position: f64,
    pub visibility: String,
    pub version: i32,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
}

impl From<crate::domain::Board> for BoardResponse {
    fn from(b: crate::domain::Board) -> Self {
        Self {
            id: b.id,
            organization_id: b.organization_id,
            name: b.name,
            description: b.description,
            position: b.position,
            visibility: b.visibility,
            version: b.version,
            created_by: b.created_by,
            created_at: b.created_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct BoardDetailResponse {
    pub board: BoardResponse,
    pub lists: Vec<ListResponse>,
}

// ===================== List =====================

#[derive(Debug, Deserialize, Validate)]
pub struct CreateListRequest {
    #[validate(length(min = 1, max = 200))]
    pub name: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateListRequest {
    #[validate(length(min = 1, max = 200))]
    pub name: String,
    pub version: i32,
}

#[derive(Debug, Serialize)]
pub struct ListResponse {
    pub id: Uuid,
    pub board_id: Uuid,
    pub name: String,
    pub position: f64,
    pub version: i32,
    pub cards: Vec<CardResponse>,
}

// ===================== Card =====================

#[derive(Debug, Deserialize, Validate)]
pub struct CreateCardRequest {
    #[validate(length(min = 1, max = 500))]
    pub title: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateCardRequest {
    #[validate(length(min = 1, max = 500))]
    pub title: String,
    pub description: Option<String>,
    /// open | done
    pub status: String,
    pub version: i32,
}

#[derive(Debug, Serialize)]
pub struct CardResponse {
    pub id: Uuid,
    pub list_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub position: f64,
    pub status: String,
    pub priority: i16,
    pub due_date: Option<DateTime<Utc>>,
    pub created_by: Uuid,
    pub completed_at: Option<DateTime<Utc>>,
    pub version: i32,
    pub created_at: DateTime<Utc>,
}

impl From<crate::domain::Card> for CardResponse {
    fn from(c: crate::domain::Card) -> Self {
        Self {
            id: c.id,
            list_id: c.list_id,
            title: c.title,
            description: c.description,
            position: c.position,
            status: c.status,
            priority: c.priority,
            due_date: c.due_date,
            created_by: c.created_by,
            completed_at: c.completed_at,
            version: c.version,
            created_at: c.created_at,
        }
    }
}

// ===================== Move =====================

/// 移动请求：`after_id` 为相对定位锚点（null=最前）；
/// card 移动可带 `list_id` 跨列，list 移动忽略该字段。
#[derive(Debug, Deserialize)]
pub struct MoveRequest {
    pub list_id: Option<Uuid>,
    pub after_id: Option<Uuid>,
}

// ===================== Label =====================

#[derive(Debug, Deserialize, Validate)]
pub struct CreateLabelRequest {
    #[validate(length(min = 1, max = 50))]
    pub name: String,
    #[validate(length(min = 1, max = 20))]
    pub color: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateLabelRequest {
    #[validate(length(min = 1, max = 50))]
    pub name: String,
    #[validate(length(min = 1, max = 20))]
    pub color: String,
}

#[derive(Debug, Serialize)]
pub struct LabelResponse {
    pub id: Uuid,
    pub name: String,
    pub color: String,
}

impl From<crate::domain::Label> for LabelResponse {
    fn from(l: crate::domain::Label) -> Self {
        Self {
            id: l.id,
            name: l.name,
            color: l.color,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct AttachLabelRequest {
    pub label_id: Uuid,
}

// ===================== Assignee =====================

#[derive(Debug, Deserialize)]
pub struct AssignRequest {
    pub user_id: Uuid,
}

// ===================== Comment =====================

#[derive(Debug, Deserialize, Validate)]
pub struct CreateCommentRequest {
    #[validate(length(min = 1, max = 5000))]
    pub content: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateCommentRequest {
    #[validate(length(min = 1, max = 5000))]
    pub content: String,
    pub version: i32,
}

#[derive(Debug, Serialize)]
pub struct CommentResponse {
    pub id: Uuid,
    pub card_id: Uuid,
    pub author_id: Uuid,
    pub content: String,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<crate::domain::CardComment> for CommentResponse {
    fn from(c: crate::domain::CardComment) -> Self {
        Self {
            id: c.id,
            card_id: c.card_id,
            author_id: c.author_id,
            content: c.content,
            version: c.version,
            created_at: c.created_at,
            updated_at: c.updated_at,
        }
    }
}
