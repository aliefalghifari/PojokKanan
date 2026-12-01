use academic_api::{build_router, config::Config, state::AppState};
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tower::ServiceExt;

fn test_state() -> AppState {
    let options = "postgres://postgres:postgres@127.0.0.1:5432/postgres"
        .parse::<PgConnectOptions>()
        .expect("connect options")
        .statement_cache_capacity(0);

    let db = PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy_with(options);

    AppState::new(
        db,
        Config {
            database_url: "postgres://localhost/postgres".to_string(),
            bind_addr: "127.0.0.1:0".to_string(),
            session_cookie_name: "session".to_string(),
            session_cookie_domain: None,
            session_ttl_hours: 168,
            cors_allowed_origin: "http://localhost:3000".to_string(),
            cookie_secure: false,
        },
    )
}

#[tokio::test]
async fn health_returns_ok_without_database() {
    let app = build_router(test_state()).expect("router");

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/health")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);

    let body = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).expect("json");

    assert_eq!(json["status"], "ok");
    assert_eq!(json["service"], "academic-hub-api");
}

#[tokio::test]
async fn non_get_without_origin_is_rejected() {
    let app = build_router(test_state()).expect("router");

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/health")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
