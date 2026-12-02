use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use academic_api::{build_router, config::Config, extract::FullSession, state::AppState};
use academic_core::{
    auth::{Account, AuthRepository, AuthService, AuthSession, SessionScope},
    error::DomainError,
    password::hash_password,
    user::{Role, User},
};
use async_trait::async_trait;
use axum::{
    body::Body,
    http::{header, HeaderMap, Request, StatusCode},
    routing::get,
    Router,
};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tower::ServiceExt;
use uuid::Uuid;

const PASSWORD: &str = "password-yang-panjang";
const NEW_PASSWORD: &str = "password-baru-yang-panjang";
const ORIGIN: &str = "http://localhost:3000";

#[derive(Clone)]
struct FakeSession {
    id: Uuid,
    user_id: Uuid,
    scope: SessionScope,
    token_hash: Vec<u8>,
}

#[derive(Default)]
struct FakeState {
    users: HashMap<Uuid, Account>,
    failures: HashMap<Uuid, u32>,
    sessions: HashMap<Uuid, FakeSession>,
}

#[derive(Clone, Default)]
struct FakeRepo {
    state: Arc<Mutex<FakeState>>,
}

impl FakeRepo {
    fn lock(&self) -> std::sync::MutexGuard<'_, FakeState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn add_user(
        &self,
        email: &str,
        must_change_password: bool,
        active: bool,
        temporary_password_expired: bool,
    ) -> Uuid {
        let id = Uuid::new_v4();
        let account = Account {
            user: User {
                id,
                email: email.to_string(),
                role: Role::User,
                must_change_password,
                timezone: "Asia/Jakarta".to_string(),
            },
            password_hash: hash_password(PASSWORD).expect("hash"),
            active,
            temporary_password_expired,
            locked: false,
        };

        self.lock().users.insert(id, account);
        id
    }

    fn session_count(&self, user_id: Uuid) -> usize {
        self.lock()
            .sessions
            .values()
            .filter(|session| session.user_id == user_id)
            .count()
    }

    fn lock_user(&self, user_id: Uuid) {
        self.lock().users.get_mut(&user_id).expect("user").locked = true;
    }

    fn password_hash(&self, user_id: Uuid) -> String {
        self.lock()
            .users
            .get(&user_id)
            .expect("user")
            .password_hash
            .clone()
    }
}

#[async_trait]
impl AuthRepository for FakeRepo {
    async fn find_account_by_email(&self, email: &str) -> Result<Option<Account>, DomainError> {
        Ok(self
            .lock()
            .users
            .values()
            .find(|account| account.user.email.eq_ignore_ascii_case(email))
            .cloned())
    }

    async fn find_session(&self, token_hash: &[u8]) -> Result<Option<AuthSession>, DomainError> {
        let state = self.lock();

        let Some(session) = state
            .sessions
            .values()
            .find(|session| session.token_hash == token_hash)
        else {
            return Ok(None);
        };

        let Some(account) = state.users.get(&session.user_id) else {
            return Ok(None);
        };

        Ok(Some(AuthSession {
            session_id: session.id,
            account: account.clone(),
            scope: session.scope,
            token_hash: session.token_hash.clone(),
        }))
    }

    async fn touch_session(&self, _session_id: Uuid) -> Result<(), DomainError> {
        Ok(())
    }

    async fn record_failed_login(&self, user_id: Uuid) -> Result<bool, DomainError> {
        let mut state = self.lock();
        let failures = state.failures.entry(user_id).or_insert(0);
        *failures += 1;

        let locked = *failures >= 5;

        if locked {
            if let Some(account) = state.users.get_mut(&user_id) {
                account.locked = true;
            }
        }

        Ok(locked)
    }

    async fn clear_login_failures(&self, user_id: Uuid) -> Result<(), DomainError> {
        let mut state = self.lock();
        state.failures.remove(&user_id);

        if let Some(account) = state.users.get_mut(&user_id) {
            account.locked = false;
        }

        Ok(())
    }

    async fn update_password_hash(&self, user_id: Uuid, hash: &str) -> Result<(), DomainError> {
        if let Some(account) = self.lock().users.get_mut(&user_id) {
            account.password_hash = hash.to_string();
        }

        Ok(())
    }

    async fn create_session(
        &self,
        user_id: Uuid,
        token_hash: &[u8],
        scope: SessionScope,
        _user_agent: Option<&str>,
        _ip: Option<&str>,
        _ttl_minutes: i64,
    ) -> Result<(), DomainError> {
        let id = Uuid::new_v4();

        self.lock().sessions.insert(
            id,
            FakeSession {
                id,
                user_id,
                scope,
                token_hash: token_hash.to_vec(),
            },
        );

        Ok(())
    }

    async fn revoke_session(&self, session_id: Uuid) -> Result<(), DomainError> {
        self.lock().sessions.remove(&session_id);
        Ok(())
    }

    async fn revoke_all_sessions(&self, user_id: Uuid) -> Result<(), DomainError> {
        self.lock()
            .sessions
            .retain(|_, session| session.user_id != user_id);

        Ok(())
    }

    async fn apply_password_change(&self, user_id: Uuid, hash: &str) -> Result<(), DomainError> {
        let mut state = self.lock();

        if let Some(account) = state.users.get_mut(&user_id) {
            account.password_hash = hash.to_string();
            account.user.must_change_password = false;
        }

        state
            .sessions
            .retain(|_, session| session.user_id != user_id);

        Ok(())
    }
}

fn config() -> Config {
    Config {
        database_url: "postgres://localhost/postgres".to_string(),
        bind_addr: "127.0.0.1:0".to_string(),
        session_cookie_name: "session".to_string(),
        session_cookie_domain: None,
        session_ttl_hours: 168,
        cors_allowed_origin: ORIGIN.to_string(),
        cookie_secure: false,
    }
}

fn lazy_pool() -> sqlx::PgPool {
    let options = "postgres://postgres:postgres@127.0.0.1:5432/postgres"
        .parse::<PgConnectOptions>()
        .expect("connect options")
        .statement_cache_capacity(0);

    PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy_with(options)
}

fn router(repo: FakeRepo) -> Router {
    let auth = Arc::new(AuthService::new(Arc::new(repo), 168 * 60));
    let state = AppState::with_auth(lazy_pool(), config(), auth);

    let test_route = Router::new()
        .route("/api/v1/_test/full", get(full_only))
        .with_state(state.clone());

    build_router(state).expect("router").merge(test_route)
}

async fn full_only(_session: FullSession) -> StatusCode {
    StatusCode::OK
}

fn request(
    method: &str,
    uri: &str,
    body: Option<Value>,
    cookie: Option<&str>,
    forwarded_for: &str,
) -> Request<Body> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::ORIGIN, ORIGIN)
        .header("x-forwarded-for", forwarded_for);

    if let Some(cookie) = cookie {
        builder = builder.header(header::COOKIE, format!("session={cookie}"));
    }

    match body {
        Some(body) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("request"),
        None => builder.body(Body::empty()).expect("request"),
    }
}

async fn send(app: &Router, request: Request<Body>) -> (StatusCode, HeaderMap, Value) {
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();

    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).expect("json")
    };

    (status, headers, json)
}

fn cookie_token(headers: &HeaderMap) -> String {
    let set_cookie = headers
        .get(header::SET_COOKIE)
        .expect("set-cookie")
        .to_str()
        .expect("cookie utf8");

    set_cookie
        .split(';')
        .next()
        .expect("pair")
        .split_once('=')
        .expect("name=value")
        .1
        .to_string()
}

async fn login(
    app: &Router,
    email: &str,
    password: &str,
    ip: &str,
) -> (StatusCode, HeaderMap, Value) {
    send(
        app,
        request(
            "POST",
            "/api/v1/auth/login",
            Some(json!({ "email": email, "password": password })),
            None,
            ip,
        ),
    )
    .await
}

fn error_message(body: &Value) -> &str {
    body["error"]["message"].as_str().expect("message")
}

fn error_code(body: &Value) -> &str {
    body["error"]["code"].as_str().expect("code")
}

#[tokio::test]
async fn unknown_email_and_wrong_password_look_identical() {
    let repo = FakeRepo::default();
    repo.add_user("user@example.com", false, true, false);
    let app = router(repo);

    let (unknown_status, unknown_headers, unknown_body) =
        login(&app, "tidak-ada@example.com", PASSWORD, "203.0.113.1").await;
    let (wrong_status, wrong_headers, wrong_body) = login(
        &app,
        "user@example.com",
        "password-yang-salah",
        "203.0.113.2",
    )
    .await;

    assert_eq!(unknown_status, StatusCode::UNAUTHORIZED);
    assert_eq!(wrong_status, StatusCode::UNAUTHORIZED);
    assert_eq!(error_message(&unknown_body), "Email atau password salah");
    assert_eq!(error_message(&unknown_body), error_message(&wrong_body));
    assert_eq!(error_code(&unknown_body), "UNAUTHENTICATED");
    assert!(unknown_headers.get(header::SET_COOKIE).is_none());
    assert!(wrong_headers.get(header::SET_COOKIE).is_none());
}

#[tokio::test]
async fn login_sets_httponly_cookie_and_me_returns_safe_profile() {
    let repo = FakeRepo::default();
    repo.add_user("user@example.com", false, true, false);
    let app = router(repo);

    let (status, headers, body) = login(&app, "user@example.com", PASSWORD, "203.0.113.3").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["user"]["email"], "user@example.com");
    assert_eq!(body["user"]["role"], "user");
    assert_eq!(body["user"]["must_change_password"], false);
    assert_eq!(body["user"]["timezone"], "Asia/Jakarta");
    assert!(!body.to_string().contains("password_hash"));

    let set_cookie = headers
        .get(header::SET_COOKIE)
        .expect("set-cookie")
        .to_str()
        .expect("utf8");
    assert!(set_cookie.starts_with("session="));
    assert!(set_cookie.contains("HttpOnly"));
    assert!(set_cookie.contains("SameSite=Lax"));

    let token = cookie_token(&headers);
    let (me_status, _, me_body) = send(
        &app,
        request("GET", "/api/v1/auth/me", None, Some(&token), "203.0.113.3"),
    )
    .await;

    assert_eq!(me_status, StatusCode::OK);
    assert_eq!(me_body["user"]["email"], "user@example.com");
    assert_eq!(me_body["user"]["must_change_password"], false);
}

#[tokio::test]
async fn password_change_scope_is_limited_to_allowed_endpoints() {
    let repo = FakeRepo::default();
    let user_id = repo.add_user("baru@example.com", true, true, false);
    let app = router(repo.clone());

    let (status, headers, body) = login(&app, "baru@example.com", PASSWORD, "203.0.113.4").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["user"]["must_change_password"], true);

    let token = cookie_token(&headers);

    let (me_status, _, me_body) = send(
        &app,
        request("GET", "/api/v1/auth/me", None, Some(&token), "203.0.113.4"),
    )
    .await;
    assert_eq!(me_status, StatusCode::OK);
    assert_eq!(me_body["user"]["must_change_password"], true);

    let (full_status, _, full_body) = send(
        &app,
        request(
            "GET",
            "/api/v1/_test/full",
            None,
            Some(&token),
            "203.0.113.4",
        ),
    )
    .await;
    assert_eq!(full_status, StatusCode::FORBIDDEN);
    assert_eq!(error_code(&full_body), "PASSWORD_CHANGE_REQUIRED");

    // Ganti password tetap diizinkan dari sesi terbatas.
    let (change_status, change_headers, change_body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/change-password",
            Some(json!({ "current_password": PASSWORD, "new_password": NEW_PASSWORD })),
            Some(&token),
            "203.0.113.4",
        ),
    )
    .await;

    assert_eq!(change_status, StatusCode::OK);
    assert_eq!(change_body["user"]["must_change_password"], false);

    let new_token = cookie_token(&change_headers);
    let (full_status, _, _) = send(
        &app,
        request(
            "GET",
            "/api/v1/_test/full",
            None,
            Some(&new_token),
            "203.0.113.4",
        ),
    )
    .await;
    assert_eq!(full_status, StatusCode::OK);

    assert_eq!(repo.session_count(user_id), 1);
}

#[tokio::test]
async fn change_password_validates_old_and_revokes_all_sessions() {
    let repo = FakeRepo::default();
    let user_id = repo.add_user("user@example.com", false, true, false);
    let app = router(repo.clone());

    let (_, headers, _) = login(&app, "user@example.com", PASSWORD, "203.0.113.5").await;
    let old_token = cookie_token(&headers);

    let (wrong_status, _, wrong_body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/change-password",
            Some(
                json!({ "current_password": "password-yang-salah", "new_password": NEW_PASSWORD }),
            ),
            Some(&old_token),
            "203.0.113.5",
        ),
    )
    .await;
    assert_eq!(wrong_status, StatusCode::BAD_REQUEST);
    assert_eq!(error_code(&wrong_body), "VALIDATION_FAILED");

    let (same_status, _, same_body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/change-password",
            Some(json!({ "current_password": PASSWORD, "new_password": PASSWORD })),
            Some(&old_token),
            "203.0.113.5",
        ),
    )
    .await;
    assert_eq!(same_status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error_code(&same_body), "RULE_VIOLATION");

    let (status, headers, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/change-password",
            Some(json!({ "current_password": PASSWORD, "new_password": NEW_PASSWORD })),
            Some(&old_token),
            "203.0.113.5",
        ),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["user"]["must_change_password"], false);
    assert_eq!(repo.session_count(user_id), 1);

    let new_token = cookie_token(&headers);
    assert_ne!(new_token, old_token);

    let (old_status, _, _) = send(
        &app,
        request(
            "GET",
            "/api/v1/auth/me",
            None,
            Some(&old_token),
            "203.0.113.5",
        ),
    )
    .await;
    assert_eq!(old_status, StatusCode::UNAUTHORIZED);

    let (new_status, _, _) = send(
        &app,
        request(
            "GET",
            "/api/v1/auth/me",
            None,
            Some(&new_token),
            "203.0.113.5",
        ),
    )
    .await;
    assert_eq!(new_status, StatusCode::OK);

    assert_ne!(
        repo.password_hash(user_id),
        hash_password(PASSWORD).expect("hash")
    );
    assert!(
        academic_core::password::verify_password(NEW_PASSWORD, &repo.password_hash(user_id)),
        "hash baru harus cocok dengan password baru"
    );
}

#[tokio::test]
async fn logout_revokes_only_current_session_and_logout_all_revokes_everything() {
    let repo = FakeRepo::default();
    let user_id = repo.add_user("user@example.com", false, true, false);
    let app = router(repo.clone());

    let (_, first_headers, _) = login(&app, "user@example.com", PASSWORD, "203.0.113.6").await;
    let (_, second_headers, _) = login(&app, "user@example.com", PASSWORD, "203.0.113.6").await;

    let first = cookie_token(&first_headers);
    let second = cookie_token(&second_headers);
    assert_eq!(repo.session_count(user_id), 2);

    let (logout_status, logout_headers, _) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/logout",
            None,
            Some(&first),
            "203.0.113.6",
        ),
    )
    .await;

    assert_eq!(logout_status, StatusCode::NO_CONTENT);
    assert!(logout_headers
        .get(header::SET_COOKIE)
        .expect("clear cookie")
        .to_str()
        .expect("utf8")
        .contains("Max-Age=0"));

    let (first_status, _, _) = send(
        &app,
        request("GET", "/api/v1/auth/me", None, Some(&first), "203.0.113.6"),
    )
    .await;
    assert_eq!(first_status, StatusCode::UNAUTHORIZED);

    let (second_status, _, _) = send(
        &app,
        request("GET", "/api/v1/auth/me", None, Some(&second), "203.0.113.6"),
    )
    .await;
    assert_eq!(second_status, StatusCode::OK);

    let (all_status, _, _) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/logout-all",
            None,
            Some(&second),
            "203.0.113.6",
        ),
    )
    .await;
    assert_eq!(all_status, StatusCode::NO_CONTENT);
    assert_eq!(repo.session_count(user_id), 0);

    let (after_status, _, _) = send(
        &app,
        request("GET", "/api/v1/auth/me", None, Some(&second), "203.0.113.6"),
    )
    .await;
    assert_eq!(after_status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn expired_temporary_password_and_disabled_account_are_generic() {
    let repo = FakeRepo::default();
    repo.add_user("kedaluwarsa@example.com", true, true, true);
    repo.add_user("nonaktif@example.com", false, false, false);
    let locked_id = repo.add_user("terkunci@example.com", false, true, false);
    repo.lock_user(locked_id);
    let app = router(repo);

    let (expired_status, expired_headers, expired_body) =
        login(&app, "kedaluwarsa@example.com", PASSWORD, "203.0.113.7").await;
    let (disabled_status, disabled_headers, disabled_body) =
        login(&app, "nonaktif@example.com", PASSWORD, "203.0.113.8").await;
    let (locked_status, locked_headers, locked_body) =
        login(&app, "terkunci@example.com", PASSWORD, "203.0.113.12").await;

    assert_eq!(expired_status, StatusCode::UNAUTHORIZED);
    assert_eq!(disabled_status, StatusCode::UNAUTHORIZED);
    assert_eq!(locked_status, StatusCode::UNAUTHORIZED);
    assert_eq!(error_message(&expired_body), "Email atau password salah");
    assert_eq!(error_message(&disabled_body), "Email atau password salah");
    assert_eq!(error_message(&locked_body), "Email atau password salah");
    assert!(expired_headers.get(header::SET_COOKIE).is_none());
    assert!(disabled_headers.get(header::SET_COOKIE).is_none());
    assert!(locked_headers.get(header::SET_COOKIE).is_none());
}

#[tokio::test]
async fn rate_limit_triggers_for_unknown_and_known_emails_alike() {
    let repo = FakeRepo::default();
    repo.add_user("user@example.com", false, true, false);
    let app = router(repo);

    for attempt in 1..=5 {
        let (status, _, body) = login(&app, "tidak-ada@example.com", PASSWORD, "203.0.113.9").await;

        if attempt < 5 {
            assert_eq!(status, StatusCode::UNAUTHORIZED);
        } else {
            assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
            assert_eq!(error_code(&body), "RATE_LIMITED");
        }
    }

    for attempt in 1..=5 {
        let (status, _, body) = login(
            &app,
            "user@example.com",
            "password-yang-salah",
            "203.0.113.10",
        )
        .await;

        if attempt < 5 {
            assert_eq!(status, StatusCode::UNAUTHORIZED);
        } else {
            assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
            assert_eq!(error_code(&body), "RATE_LIMITED");
        }
    }

    // Password benar pun tetap ditolak selama lockout berjalan.
    let (status, _, body) = login(&app, "user@example.com", PASSWORD, "203.0.113.10").await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(error_code(&body), "RATE_LIMITED");
}

#[tokio::test]
async fn protected_endpoints_require_a_session() {
    let repo = FakeRepo::default();
    let app = router(repo);

    for (method, uri) in [
        ("GET", "/api/v1/auth/me"),
        ("POST", "/api/v1/auth/logout"),
        ("POST", "/api/v1/auth/logout-all"),
        ("POST", "/api/v1/auth/change-password"),
    ] {
        let (status, _, body) = send(&app, request(method, uri, None, None, "203.0.113.11")).await;

        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
        assert_eq!(error_code(&body), "UNAUTHENTICATED");
    }
}
