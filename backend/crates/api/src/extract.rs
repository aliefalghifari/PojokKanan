//! Ekstraktor sesi dan konteks klien.
//!
//! `CurrentSession` menerima sesi penuh maupun sesi `password_change`.
//! `FullSession` menolak sesi terbatas dengan `403 PASSWORD_CHANGE_REQUIRED`,
//! dan wajib dipakai endpoint di luar ganti-password/me/logout.

use std::net::{IpAddr, SocketAddr};

use academic_core::auth::{AuthSession, SessionScope};
use axum::{
    extract::{ConnectInfo, FromRequestParts},
    http::{header, request::Parts},
};

use crate::{cookies, error::ApiError, state::AppState};

pub struct CurrentSession {
    pub session: AuthSession,
}

pub struct FullSession(pub AuthSession);

/// Sesi penuh dengan `role = admin` yang dibaca dari database pada request ini.
pub struct AdminSession(pub AuthSession);

pub struct ClientContext {
    pub ip: Option<String>,
    pub user_agent: Option<String>,
}

impl FromRequestParts<AppState> for CurrentSession {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = cookies::session_token(&parts.headers, &state.config.session_cookie_name)
            .ok_or(ApiError::Unauthenticated)?;

        let session = state.auth.authenticate(&token).await?;

        Ok(Self { session })
    }
}

impl FromRequestParts<AppState> for FullSession {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let current = CurrentSession::from_request_parts(parts, state).await?;

        if current.session.scope == SessionScope::PasswordChange
            || current.session.must_change_password()
        {
            return Err(ApiError::PasswordChangeRequired);
        }

        Ok(Self(current.session))
    }
}

impl FromRequestParts<AppState> for AdminSession {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let FullSession(session) = FullSession::from_request_parts(parts, state).await?;

        // Peran dibaca dari baris `users` yang dimuat saat autentikasi, bukan
        // dari input klien atau klaim yang bisa dipalsukan.
        if !session.user().is_admin() {
            return Err(ApiError::forbidden("Hanya admin yang boleh mengakses"));
        }

        Ok(Self(session))
    }
}

impl FromRequestParts<AppState> for ClientContext {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // Utamakan alamat koneksi langsung. Header forwarded hanya dipakai bila
        // server tidak dijalankan dengan ConnectInfo (mis. unit test).
        let direct_ip = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ConnectInfo(address)| address.ip().to_string());

        let forwarded_ip = header_string(parts, "x-forwarded-for")
            .and_then(|value| value.split(',').next().map(str::trim).map(str::to_string));

        let real_ip = header_string(parts, "x-real-ip");

        let ip = direct_ip
            .or(forwarded_ip)
            .or(real_ip)
            .filter(|value| value.parse::<IpAddr>().is_ok());

        // Batasi panjang user agent supaya tidak memenuhi kolom `text`.
        let user_agent =
            header_string(parts, header::USER_AGENT.as_str()).map(|value| truncate(&value, 512));

        Ok(Self { ip, user_agent })
    }
}

fn header_string(parts: &Parts, name: &str) -> Option<String> {
    parts
        .headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn truncate(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}
