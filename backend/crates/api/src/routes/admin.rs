use academic_core::{
    admin::{AdminUser, AuditEntry, AuditFilter, TemporaryPassword},
    user::Role,
};
use axum::{
    extract::{rejection::JsonRejection, Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{error::ApiError, extract::AdminSession, state::AppState};

#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub email: String,
    pub role: Role,
}

#[derive(Debug, Deserialize)]
pub struct ChangeRoleRequest {
    pub role: Role,
}

#[derive(Debug, Deserialize)]
pub struct AuditQuery {
    pub actor_id: Option<Uuid>,
    pub action: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct AdminUserDto {
    pub id: Uuid,
    pub email: String,
    pub role: Role,
    pub status: &'static str,
    pub must_change_password: bool,
    pub timezone: String,
    pub created_at: DateTime<Utc>,
    pub temporary_password_expires_at: Option<DateTime<Utc>>,
}

impl From<AdminUser> for AdminUserDto {
    fn from(user: AdminUser) -> Self {
        Self {
            id: user.id,
            email: user.email,
            role: user.role,
            status: if user.active { "active" } else { "disabled" },
            must_change_password: user.must_change_password,
            timezone: user.timezone,
            created_at: user.created_at,
            temporary_password_expires_at: user.temporary_password_expires_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct UserListResponse {
    pub users: Vec<AdminUserDto>,
}

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub user: AdminUserDto,
}

#[derive(Debug, Serialize)]
pub struct TemporaryPasswordResponse {
    pub user: AdminUserDto,
    pub temporary_password: String,
    pub expires_at: DateTime<Utc>,
}

impl From<TemporaryPassword> for TemporaryPasswordResponse {
    fn from(result: TemporaryPassword) -> Self {
        Self {
            user: AdminUserDto::from(result.user),
            temporary_password: result.password,
            expires_at: result.expires_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AuditLogDto {
    pub id: i64,
    pub actor_id: Option<Uuid>,
    pub actor_email: Option<String>,
    pub action: String,
    pub target_type: Option<String>,
    pub target_id: Option<Uuid>,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

impl From<AuditEntry> for AuditLogDto {
    fn from(entry: AuditEntry) -> Self {
        Self {
            id: entry.id,
            actor_id: entry.actor_id,
            actor_email: entry.actor_email,
            action: entry.action,
            target_type: entry.target_type,
            target_id: entry.target_id,
            metadata: entry.metadata,
            created_at: entry.created_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AuditListResponse {
    pub logs: Vec<AuditLogDto>,
}

pub async fn list_users(
    State(state): State<AppState>,
    _admin: AdminSession,
) -> Result<Json<UserListResponse>, ApiError> {
    let users = state.admin.list_users().await?;

    Ok(Json(UserListResponse {
        users: users.into_iter().map(AdminUserDto::from).collect(),
    }))
}

pub async fn create_user(
    State(state): State<AppState>,
    admin: AdminSession,
    payload: Result<Json<CreateUserRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<TemporaryPasswordResponse>), ApiError> {
    let payload = parse_json(payload)?;

    let result = state
        .admin
        .create_user(admin.0.user(), &payload.email, payload.role)
        .await?;

    Ok((StatusCode::CREATED, Json(result.into())))
}

pub async fn change_role(
    State(state): State<AppState>,
    admin: AdminSession,
    Path(user_id): Path<Uuid>,
    payload: Result<Json<ChangeRoleRequest>, JsonRejection>,
) -> Result<Json<UserResponse>, ApiError> {
    let payload = parse_json(payload)?;

    let user = state
        .admin
        .change_role(admin.0.user(), user_id, payload.role)
        .await?;

    Ok(Json(UserResponse { user: user.into() }))
}

pub async fn reset_password(
    State(state): State<AppState>,
    admin: AdminSession,
    Path(user_id): Path<Uuid>,
) -> Result<Json<TemporaryPasswordResponse>, ApiError> {
    let result = state.admin.reset_password(admin.0.user(), user_id).await?;

    Ok(Json(result.into()))
}

pub async fn disable_user(
    State(state): State<AppState>,
    admin: AdminSession,
    Path(user_id): Path<Uuid>,
) -> Result<Json<UserResponse>, ApiError> {
    let user = state.admin.disable_user(admin.0.user(), user_id).await?;

    Ok(Json(UserResponse { user: user.into() }))
}

pub async fn enable_user(
    State(state): State<AppState>,
    admin: AdminSession,
    Path(user_id): Path<Uuid>,
) -> Result<Json<UserResponse>, ApiError> {
    let user = state.admin.enable_user(admin.0.user(), user_id).await?;

    Ok(Json(UserResponse { user: user.into() }))
}

pub async fn list_audit_logs(
    State(state): State<AppState>,
    _admin: AdminSession,
    Query(query): Query<AuditQuery>,
) -> Result<Json<AuditListResponse>, ApiError> {
    let filter = AuditFilter {
        actor_id: query.actor_id,
        action: query.action.filter(|value| !value.trim().is_empty()),
        from: parse_time(query.from.as_deref(), "from")?,
        to: parse_time(query.to.as_deref(), "to")?,
        limit: query.limit,
    };

    let logs = state.admin.audit_logs(&filter).await?;

    Ok(Json(AuditListResponse {
        logs: logs.into_iter().map(AuditLogDto::from).collect(),
    }))
}

fn parse_json<T>(payload: Result<Json<T>, JsonRejection>) -> Result<T, ApiError> {
    payload
        .map(|Json(value)| value)
        .map_err(|_| ApiError::validation("Body JSON tidak valid"))
}

fn parse_time(value: Option<&str>, field: &str) -> Result<Option<DateTime<Utc>>, ApiError> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    DateTime::parse_from_rfc3339(value)
        .map(|value| Some(value.with_timezone(&Utc)))
        .map_err(|_| ApiError::validation(format!("{field} harus berupa timestamp RFC 3339")))
}
