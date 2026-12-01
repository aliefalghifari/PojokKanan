use axum::{
    extract::{Request, State},
    http::{header, Method},
    middleware::Next,
    response::Response,
};

use crate::{error::ApiError, state::AppState};

/// Menolak request non-GET yang tidak berasal dari origin frontend.
///
/// Ini lapisan pertahanan CSRF di samping `SameSite=Lax`. Request tanpa `Origin`
/// hanya diterima bila `Referer` cocok, sehingga pemanggilan dari browser selalu
/// membawa salah satunya.
pub async fn origin_guard(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    if matches!(
        *request.method(),
        Method::GET | Method::HEAD | Method::OPTIONS
    ) {
        return Ok(next.run(request).await);
    }

    let allowed = state.config.cors_allowed_origin.as_str();

    let origin_matches = request
        .headers()
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|origin| origin == allowed);

    let referer_matches = request
        .headers()
        .get(header::REFERER)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|referer| referer.starts_with(allowed));

    if origin_matches || referer_matches {
        Ok(next.run(request).await)
    } else {
        Err(ApiError::forbidden("Origin request tidak diizinkan"))
    }
}
