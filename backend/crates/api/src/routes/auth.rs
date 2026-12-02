use academic_core::{
    auth::{ClientInfo, LoginResult},
    user::{Role, User},
};
use axum::{
    extract::{rejection::JsonRejection, State},
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    cookies,
    error::ApiError,
    extract::{ClientContext, CurrentSession},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Serialize)]
pub struct UserDto {
    pub id: Uuid,
    pub email: String,
    pub role: Role,
    pub must_change_password: bool,
    pub timezone: String,
}

impl From<&User> for UserDto {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            email: user.email.clone(),
            role: user.role,
            must_change_password: user.must_change_password,
            timezone: user.timezone.clone(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub user: UserDto,
}

pub async fn login(
    State(state): State<AppState>,
    client: ClientContext,
    payload: Result<Json<LoginRequest>, JsonRejection>,
) -> Result<Response, ApiError> {
    let payload = parse_json(payload)?;

    let result = state
        .auth
        .login(
            &payload.email,
            &payload.password,
            ClientInfo {
                ip: client.ip.as_deref(),
                user_agent: client.user_agent.as_deref(),
            },
        )
        .await?;

    session_response(&state, result, StatusCode::OK)
}

pub async fn me(current: CurrentSession) -> Json<UserResponse> {
    Json(UserResponse {
        user: UserDto::from(current.session.user()),
    })
}

pub async fn logout(
    State(state): State<AppState>,
    current: CurrentSession,
) -> Result<Response, ApiError> {
    state.auth.logout(&current.session).await?;
    clear_session_response(&state, StatusCode::NO_CONTENT)
}

pub async fn logout_all(
    State(state): State<AppState>,
    current: CurrentSession,
) -> Result<Response, ApiError> {
    state.auth.logout_all(&current.session).await?;
    clear_session_response(&state, StatusCode::NO_CONTENT)
}

pub async fn change_password(
    State(state): State<AppState>,
    current: CurrentSession,
    client: ClientContext,
    payload: Result<Json<ChangePasswordRequest>, JsonRejection>,
) -> Result<Response, ApiError> {
    let payload = parse_json(payload)?;

    let result = state
        .auth
        .change_password(
            &current.session,
            &payload.current_password,
            &payload.new_password,
            ClientInfo {
                ip: client.ip.as_deref(),
                user_agent: client.user_agent.as_deref(),
            },
        )
        .await?;

    session_response(&state, result, StatusCode::OK)
}

fn parse_json<T>(payload: Result<Json<T>, JsonRejection>) -> Result<T, ApiError> {
    payload
        .map(|Json(value)| value)
        .map_err(|_| ApiError::validation("Body JSON tidak valid"))
}

fn session_response(
    state: &AppState,
    result: LoginResult,
    status: StatusCode,
) -> Result<Response, ApiError> {
    let cookie =
        cookies::set_session_cookie(&state.config, &result.token, result.expires_in_seconds);

    let mut response = (
        status,
        Json(UserResponse {
            user: UserDto::from(&result.user),
        }),
    )
        .into_response();

    response
        .headers_mut()
        .append(header::SET_COOKIE, cookie_header(cookie)?);

    Ok(response)
}

fn clear_session_response(state: &AppState, status: StatusCode) -> Result<Response, ApiError> {
    let mut response = status.into_response();

    response.headers_mut().append(
        header::SET_COOKIE,
        cookie_header(cookies::clear_session_cookie(&state.config))?,
    );

    Ok(response)
}

fn cookie_header(value: String) -> Result<HeaderValue, ApiError> {
    HeaderValue::from_str(&value).map_err(|_| {
        ApiError::Internal(anyhow::anyhow!(
            "nilai cookie sesi tidak valid; periksa SESSION_COOKIE_DOMAIN"
        ))
    })
}
