use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use sea_orm::{ActiveModelTrait, EntityTrait, QueryOrder, QuerySelect, Set};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::state::AppState;

use super::entity::{self, Column, Entity as Users};
use super::password::hash_password;

const MIN_PASSWORD_LEN: usize = 8;
const DEFAULT_PAGE_SIZE: u64 = 50;
const MAX_PAGE_SIZE: u64 = 100;

#[derive(serde::Deserialize)]
pub struct ListUsersParams {
    /// Maximum number of users to return (default 50, max 100).
    pub limit: Option<u64>,
    /// Number of users to skip (default 0).
    pub offset: Option<u64>,
}

#[derive(serde::Deserialize)]
pub struct CreateUserRequest {
    pub email: String,
    pub name: String,
    pub password: String,
}

#[derive(serde::Deserialize)]
pub struct UpdateUserRequest {
    pub email: Option<String>,
    pub name: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(serde::Serialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    pub is_active: bool,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}

impl From<entity::Model> for UserResponse {
    fn from(model: entity::Model) -> Self {
        Self {
            id: model.id,
            email: model.email,
            name: model.name,
            is_active: model.is_active,
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

/// POST /api/users
pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserRequest>,
) -> AppResult<impl IntoResponse> {
    if payload.password.len() < MIN_PASSWORD_LEN {
        return Err(AppError::ValidationError(format!(
            "password must be at least {MIN_PASSWORD_LEN} characters"
        )));
    }

    let password_hash = hash_password(&payload.password)?;

    let user = entity::ActiveModel {
        id: Set(Uuid::new_v4()),
        email: Set(payload.email),
        name: Set(payload.name),
        password_hash: Set(password_hash),
        is_active: Set(true),
        created_at: Set(chrono::Utc::now().fixed_offset()),
        updated_at: Set(chrono::Utc::now().fixed_offset()),
    };

    let user = user.insert(&state.db).await.map_err(AppError::from)?;
    Ok((StatusCode::CREATED, Json(UserResponse::from(user))))
}

/// GET /api/users?limit=&offset=
pub async fn list_users(
    State(state): State<AppState>,
    Query(params): Query<ListUsersParams>,
) -> AppResult<impl IntoResponse> {
    let limit = params.limit.unwrap_or(DEFAULT_PAGE_SIZE);
    if limit == 0 || limit > MAX_PAGE_SIZE {
        return Err(AppError::ValidationError(format!(
            "limit must be between 1 and {MAX_PAGE_SIZE}"
        )));
    }
    let offset = params.offset.unwrap_or(0);

    let users = Users::find()
        .order_by_asc(Column::CreatedAt)
        .limit(limit)
        .offset(offset)
        .all(&state.db)
        .await
        .map_err(AppError::from)?;
    let responses: Vec<UserResponse> = users.into_iter().map(UserResponse::from).collect();
    Ok(Json(responses))
}

/// GET /api/users/:id
pub async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let user = Users::find_by_id(id)
        .one(&state.db)
        .await
        .map_err(AppError::from)?
        .ok_or(AppError::NotFound(format!("User with id {} not found", id)))?;

    Ok(Json(UserResponse::from(user)))
}

/// PUT /api/users/:id
pub async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateUserRequest>,
) -> AppResult<impl IntoResponse> {
    let user = Users::find_by_id(id)
        .one(&state.db)
        .await
        .map_err(AppError::from)?
        .ok_or(AppError::NotFound(format!("User with id {} not found", id)))?;

    let mut user: entity::ActiveModel = user.into();

    if let Some(email) = payload.email {
        user.email = Set(email);
    }
    if let Some(name) = payload.name {
        user.name = Set(name);
    }
    if let Some(is_active) = payload.is_active {
        user.is_active = Set(is_active);
    }
    user.updated_at = Set(chrono::Utc::now().fixed_offset());

    let user = user.update(&state.db).await.map_err(AppError::from)?;
    Ok(Json(UserResponse::from(user)))
}

/// DELETE /api/users/:id
pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let result = Users::delete_by_id(id)
        .exec(&state.db)
        .await
        .map_err(AppError::from)?;

    if result.rows_affected == 0 {
        return Err(AppError::NotFound(format!("User with id {} not found", id)));
    }

    Ok(StatusCode::NO_CONTENT)
}
