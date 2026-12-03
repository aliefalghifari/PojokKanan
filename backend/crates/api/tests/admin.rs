use std::sync::{Arc, Mutex, MutexGuard};

use academic_api::{build_router, config::Config, state::AppState};
use academic_core::{
    admin::{AdminRepository, AdminUser, AuditEntry, AuditFilter},
    auth::{Account, AuthRepository, AuthService, AuthSession, SessionScope},
    error::DomainError,
    password::{hash_password, verify_password},
    session::hash_token,
    user::{Role, User},
};
use async_trait::async_trait;
use axum::{
    body::Body,
    http::{header, HeaderMap, Request, StatusCode},
};
use chrono::{DateTime, Utc};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tower::ServiceExt;
use uuid::Uuid;

const ORIGIN: &str = "http://localhost:3000";
const ADMIN_PASSWORD: &str = "password-admin-panjang";
const USER_PASSWORD: &str = "password-user-panjang";

#[derive(Clone)]
struct FakeUser {
    id: Uuid,
    email: String,
    role: Role,
    active: bool,
    must_change_password: bool,
    timezone: String,
    password_hash: String,
    temporary_password_expires_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
}

#[derive(Clone)]
struct FakeSession {
    id: Uuid,
    user_id: Uuid,
    token_hash: Vec<u8>,
    scope: SessionScope,
}

#[derive(Default)]
struct FakeStore {
    users: Vec<FakeUser>,
    sessions: Vec<FakeSession>,
    audit: Vec<AuditEntry>,
    next_audit_id: i64,
}

impl FakeStore {
    fn user(&self, id: Uuid) -> Option<&FakeUser> {
        self.users.iter().find(|user| user.id == id)
    }

    fn user_mut(&mut self, id: Uuid) -> Option<&mut FakeUser> {
        self.users.iter_mut().find(|user| user.id == id)
    }

    fn audit(&mut self, actor_id: Uuid, action: &str, target_id: Uuid, metadata: Value) {
        self.next_audit_id += 1;

        let actor_email = self.user(actor_id).map(|user| user.email.clone());

        self.audit.push(AuditEntry {
            id: self.next_audit_id,
            actor_id: Some(actor_id),
            actor_email,
            action: action.to_string(),
            target_type: Some("user".to_string()),
            target_id: Some(target_id),
            metadata,
            created_at: Utc::now(),
        });
    }

    fn active_admin_count_excluding(&self, excluded: Uuid) -> usize {
        self.users
            .iter()
            .filter(|user| user.id != excluded && user.active && user.role == Role::Admin)
            .count()
    }
}

#[derive(Clone, Default)]
struct FakeRepo {
    store: Arc<Mutex<FakeStore>>,
}

impl FakeRepo {
    fn lock(&self) -> MutexGuard<'_, FakeStore> {
        self.store
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn add_user(&self, email: &str, role: Role, active: bool) -> Uuid {
        let id = Uuid::new_v4();
        let password = if role == Role::Admin {
            ADMIN_PASSWORD
        } else {
            USER_PASSWORD
        };

        self.lock().users.push(FakeUser {
            id,
            email: email.to_string(),
            role,
            active,
            must_change_password: false,
            timezone: "Asia/Jakarta".to_string(),
            password_hash: hash_password(password).expect("hash"),
            temporary_password_expires_at: None,
            created_at: Utc::now(),
        });

        id
    }

    fn add_session(&self, user_id: Uuid, token: &str, scope: SessionScope) {
        self.lock().sessions.push(FakeSession {
            id: Uuid::new_v4(),
            user_id,
            token_hash: hash_token(token),
            scope,
        });
    }

    fn session_count(&self, user_id: Uuid) -> usize {
        self.lock()
            .sessions
            .iter()
            .filter(|session| session.user_id == user_id)
            .count()
    }

    fn user(&self, id: Uuid) -> FakeUser {
        self.lock().user(id).expect("user").clone()
    }

    fn audit_actions(&self) -> Vec<String> {
        self.lock()
            .audit
            .iter()
            .map(|entry| entry.action.clone())
            .collect()
    }
}

fn admin_user(user: &FakeUser) -> AdminUser {
    AdminUser {
        id: user.id,
        email: user.email.clone(),
        role: user.role,
        active: user.active,
        must_change_password: user.must_change_password,
        timezone: user.timezone.clone(),
        created_at: user.created_at,
        temporary_password_expires_at: user.temporary_password_expires_at,
    }
}

#[async_trait]
impl AuthRepository for FakeRepo {
    async fn find_account_by_email(&self, email: &str) -> Result<Option<Account>, DomainError> {
        Ok(self
            .lock()
            .users
            .iter()
            .find(|user| user.email.eq_ignore_ascii_case(email))
            .map(|user| Account {
                user: User {
                    id: user.id,
                    email: user.email.clone(),
                    role: user.role,
                    must_change_password: user.must_change_password,
                    timezone: user.timezone.clone(),
                },
                password_hash: user.password_hash.clone(),
                active: user.active,
                temporary_password_expired: user
                    .temporary_password_expires_at
                    .map(|expiry| expiry <= Utc::now())
                    .unwrap_or(false),
                locked: false,
            }))
    }

    async fn find_session(&self, token_hash: &[u8]) -> Result<Option<AuthSession>, DomainError> {
        let store = self.lock();

        let Some(session) = store
            .sessions
            .iter()
            .find(|session| session.token_hash == token_hash)
        else {
            return Ok(None);
        };

        let Some(user) = store.user(session.user_id) else {
            return Ok(None);
        };

        Ok(Some(AuthSession {
            session_id: session.id,
            account: Account {
                user: User {
                    id: user.id,
                    email: user.email.clone(),
                    role: user.role,
                    must_change_password: user.must_change_password,
                    timezone: user.timezone.clone(),
                },
                password_hash: user.password_hash.clone(),
                active: user.active,
                temporary_password_expired: false,
                locked: false,
            },
            scope: session.scope,
            token_hash: session.token_hash.clone(),
        }))
    }

    async fn touch_session(&self, _session_id: Uuid) -> Result<(), DomainError> {
        Ok(())
    }

    async fn record_failed_login(&self, _user_id: Uuid) -> Result<bool, DomainError> {
        Ok(false)
    }

    async fn clear_login_failures(&self, _user_id: Uuid) -> Result<(), DomainError> {
        Ok(())
    }

    async fn update_password_hash(&self, user_id: Uuid, hash: &str) -> Result<(), DomainError> {
        if let Some(user) = self.lock().user_mut(user_id) {
            user.password_hash = hash.to_string();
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
        self.lock().sessions.push(FakeSession {
            id: Uuid::new_v4(),
            user_id,
            token_hash: token_hash.to_vec(),
            scope,
        });

        Ok(())
    }

    async fn revoke_session(&self, session_id: Uuid) -> Result<(), DomainError> {
        self.lock()
            .sessions
            .retain(|session| session.id != session_id);
        Ok(())
    }

    async fn revoke_all_sessions(&self, user_id: Uuid) -> Result<(), DomainError> {
        self.lock()
            .sessions
            .retain(|session| session.user_id != user_id);
        Ok(())
    }

    async fn apply_password_change(&self, user_id: Uuid, hash: &str) -> Result<(), DomainError> {
        let mut store = self.lock();

        if let Some(user) = store.user_mut(user_id) {
            user.password_hash = hash.to_string();
            user.must_change_password = false;
        }

        store.sessions.retain(|session| session.user_id != user_id);

        Ok(())
    }
}

#[async_trait]
impl AdminRepository for FakeRepo {
    async fn list_users(&self) -> Result<Vec<AdminUser>, DomainError> {
        Ok(self.lock().users.iter().map(admin_user).collect())
    }

    async fn find_user(&self, user_id: Uuid) -> Result<Option<AdminUser>, DomainError> {
        Ok(self.lock().user(user_id).map(admin_user))
    }

    async fn create_user(
        &self,
        actor_id: Uuid,
        email: &str,
        role: Role,
        password_hash: &str,
        expires_at: DateTime<Utc>,
    ) -> Result<AdminUser, DomainError> {
        let mut store = self.lock();

        if store
            .users
            .iter()
            .any(|user| user.email.eq_ignore_ascii_case(email))
        {
            return Err(DomainError::EmailTaken);
        }

        let user = FakeUser {
            id: Uuid::new_v4(),
            email: email.to_string(),
            role,
            active: true,
            must_change_password: true,
            timezone: "Asia/Jakarta".to_string(),
            password_hash: password_hash.to_string(),
            temporary_password_expires_at: Some(expires_at),
            created_at: Utc::now(),
        };

        store.users.push(user.clone());
        store.audit(
            actor_id,
            "user.create",
            user.id,
            json!({ "role": role.as_str() }),
        );

        Ok(admin_user(&user))
    }

    async fn set_role(
        &self,
        actor_id: Uuid,
        target_id: Uuid,
        role: Role,
    ) -> Result<AdminUser, DomainError> {
        let mut store = self.lock();

        let Some(current) = store.user(target_id).cloned() else {
            return Err(DomainError::UserNotFound);
        };

        if current.role == Role::Admin
            && current.active
            && role != Role::Admin
            && store.active_admin_count_excluding(target_id) == 0
        {
            return Err(DomainError::LastAdmin);
        }

        if let Some(user) = store.user_mut(target_id) {
            user.role = role;
        }

        store
            .sessions
            .retain(|session| session.user_id != target_id);
        store.audit(
            actor_id,
            "user.role_change",
            target_id,
            json!({ "previous_role": current.role.as_str(), "role": role.as_str() }),
        );

        Ok(admin_user(&store.user(target_id).expect("user").clone()))
    }

    async fn reset_password(
        &self,
        actor_id: Uuid,
        target_id: Uuid,
        password_hash: &str,
        expires_at: DateTime<Utc>,
    ) -> Result<AdminUser, DomainError> {
        let mut store = self.lock();

        if store.user(target_id).is_none() {
            return Err(DomainError::UserNotFound);
        }

        if let Some(user) = store.user_mut(target_id) {
            user.password_hash = password_hash.to_string();
            user.must_change_password = true;
            user.temporary_password_expires_at = Some(expires_at);
        }

        store
            .sessions
            .retain(|session| session.user_id != target_id);
        store.audit(
            actor_id,
            "user.password_reset",
            target_id,
            json!({ "expires_at": expires_at }),
        );

        Ok(admin_user(&store.user(target_id).expect("user").clone()))
    }

    async fn set_active(
        &self,
        actor_id: Uuid,
        target_id: Uuid,
        active: bool,
    ) -> Result<AdminUser, DomainError> {
        let mut store = self.lock();

        let Some(current) = store.user(target_id).cloned() else {
            return Err(DomainError::UserNotFound);
        };

        if !active
            && current.active
            && current.role == Role::Admin
            && store.active_admin_count_excluding(target_id) == 0
        {
            return Err(DomainError::LastAdmin);
        }

        if let Some(user) = store.user_mut(target_id) {
            user.active = active;
        }

        if !active {
            store
                .sessions
                .retain(|session| session.user_id != target_id);
        }

        store.audit(
            actor_id,
            if active {
                "user.enable"
            } else {
                "user.disable"
            },
            target_id,
            json!({ "status": if active { "active" } else { "disabled" } }),
        );

        Ok(admin_user(&store.user(target_id).expect("user").clone()))
    }

    async fn list_audit_logs(&self, filter: &AuditFilter) -> Result<Vec<AuditEntry>, DomainError> {
        let store = self.lock();

        let mut logs: Vec<AuditEntry> = store
            .audit
            .iter()
            .filter(|entry| {
                filter
                    .actor_id
                    .map(|actor| entry.actor_id == Some(actor))
                    .unwrap_or(true)
                    && filter
                        .action
                        .as_ref()
                        .map(|action| &entry.action == action)
                        .unwrap_or(true)
                    && filter
                        .from
                        .map(|from| entry.created_at >= from)
                        .unwrap_or(true)
                    && filter.to.map(|to| entry.created_at < to).unwrap_or(true)
            })
            .cloned()
            .collect();

        logs.sort_by(|a, b| b.created_at.cmp(&a.created_at).then(b.id.cmp(&a.id)));
        logs.truncate(filter.normalized_limit() as usize);

        Ok(logs)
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

fn router(repo: FakeRepo) -> axum::Router {
    let auth = Arc::new(AuthService::new(Arc::new(repo.clone()), 168 * 60));
    let admin = Arc::new(academic_core::admin::AdminService::new(Arc::new(repo)));
    let state = AppState::with_services(lazy_pool(), config(), auth, admin);

    build_router(state).expect("router")
}

fn request(
    method: &str,
    uri: &str,
    body: Option<Value>,
    cookie: Option<&str>,
    ip: &str,
) -> Request<Body> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::ORIGIN, ORIGIN)
        .header("x-forwarded-for", ip);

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

async fn send(app: &axum::Router, request: Request<Body>) -> (StatusCode, HeaderMap, Value) {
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

fn error_code(body: &Value) -> &str {
    body["error"]["code"].as_str().expect("code")
}

fn cookie_token(headers: &HeaderMap) -> String {
    headers
        .get(header::SET_COOKIE)
        .expect("set-cookie")
        .to_str()
        .expect("utf8")
        .split(';')
        .next()
        .expect("pair")
        .split_once('=')
        .expect("name=value")
        .1
        .to_string()
}

async fn login(app: &axum::Router, email: &str, password: &str) -> (StatusCode, HeaderMap, Value) {
    send(
        app,
        request(
            "POST",
            "/api/v1/auth/login",
            Some(json!({ "email": email, "password": password })),
            None,
            "203.0.113.50",
        ),
    )
    .await
}

#[tokio::test]
async fn admin_endpoints_require_full_admin_session() {
    let repo = FakeRepo::default();
    let admin_id = repo.add_user("admin@example.com", Role::Admin, true);
    let user_id = repo.add_user("user@example.com", Role::User, true);
    let pending_id = repo.add_user("baru@example.com", Role::Admin, true);

    repo.add_session(admin_id, "token-admin", SessionScope::Full);
    repo.add_session(user_id, "token-user", SessionScope::Full);
    repo.add_session(pending_id, "token-pending", SessionScope::PasswordChange);

    let app = router(repo);

    // Tanpa sesi.
    let (status, _, body) = send(
        &app,
        request("GET", "/api/v1/admin/users", None, None, "203.0.113.51"),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(error_code(&body), "UNAUTHENTICATED");

    // Sesi pengguna biasa.
    for (method, uri) in [
        ("GET", "/api/v1/admin/users"),
        ("POST", "/api/v1/admin/users"),
        (
            "PATCH",
            "/api/v1/admin/users/00000000-0000-0000-0000-000000000000/role",
        ),
        (
            "POST",
            "/api/v1/admin/users/00000000-0000-0000-0000-000000000000/reset-password",
        ),
        ("GET", "/api/v1/admin/audit-logs"),
    ] {
        let (status, _, body) = send(
            &app,
            request(method, uri, None, Some("token-user"), "203.0.113.52"),
        )
        .await;

        assert_eq!(status, StatusCode::FORBIDDEN, "{method} {uri}");
        assert_eq!(error_code(&body), "FORBIDDEN");
    }

    // Sesi terbatas wajib ganti password, meskipun role-nya admin.
    let (status, _, body) = send(
        &app,
        request(
            "GET",
            "/api/v1/admin/users",
            None,
            Some("token-pending"),
            "203.0.113.53",
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(error_code(&body), "PASSWORD_CHANGE_REQUIRED");

    // Admin penuh boleh.
    let (status, _, body) = send(
        &app,
        request(
            "GET",
            "/api/v1/admin/users",
            None,
            Some("token-admin"),
            "203.0.113.54",
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["users"].as_array().expect("users").len(), 3);
}

#[tokio::test]
async fn admin_creates_user_and_temporary_password_is_shown_once() {
    let repo = FakeRepo::default();
    let admin_id = repo.add_user("admin@example.com", Role::Admin, true);
    repo.add_session(admin_id, "token-admin", SessionScope::Full);
    let app = router(repo.clone());

    let (status, _, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/admin/users",
            Some(json!({ "email": "  Baru@Example.COM ", "role": "user" })),
            Some("token-admin"),
            "203.0.113.55",
        ),
    )
    .await;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["user"]["email"], "baru@example.com");
    assert_eq!(body["user"]["role"], "user");
    assert_eq!(body["user"]["status"], "active");
    assert_eq!(body["user"]["must_change_password"], true);

    let temporary_password = body["temporary_password"]
        .as_str()
        .expect("temporary_password")
        .to_string();
    assert_eq!(temporary_password.chars().count(), 20);
    assert!(body["expires_at"]
        .as_str()
        .expect("expires_at")
        .contains('T'));

    // Password sementara bisa dipakai login dan menghasilkan sesi terbatas.
    let (login_status, login_headers, login_body) =
        login(&app, "baru@example.com", &temporary_password).await;
    assert_eq!(login_status, StatusCode::OK);
    assert_eq!(login_body["user"]["must_change_password"], true);
    let limited_token = cookie_token(&login_headers);

    let (limited_status, _, limited_body) = send(
        &app,
        request(
            "GET",
            "/api/v1/admin/users",
            None,
            Some(&limited_token),
            "203.0.113.56",
        ),
    )
    .await;
    assert_eq!(limited_status, StatusCode::FORBIDDEN);
    assert_eq!(error_code(&limited_body), "PASSWORD_CHANGE_REQUIRED");

    // Daftar akun tidak memuat hash atau password sementara.
    let (list_status, _, list_body) = send(
        &app,
        request(
            "GET",
            "/api/v1/admin/users",
            None,
            Some("token-admin"),
            "203.0.113.57",
        ),
    )
    .await;
    assert_eq!(list_status, StatusCode::OK);
    assert_eq!(list_body["users"].as_array().expect("users").len(), 2);

    let serialized = list_body.to_string();
    assert!(!serialized.contains("password_hash"));
    assert!(!serialized.contains(&temporary_password));
    assert!(list_body["users"]
        .as_array()
        .expect("users")
        .iter()
        .all(
            |user| user.get("temporary_password").is_none() && user.get("password_hash").is_none()
        ));
}

#[tokio::test]
async fn duplicate_and_invalid_emails_are_rejected() {
    let repo = FakeRepo::default();
    let admin_id = repo.add_user("admin@example.com", Role::Admin, true);
    repo.add_user("ada@example.com", Role::User, true);
    repo.add_session(admin_id, "token-admin", SessionScope::Full);
    let app = router(repo.clone());

    let (status, _, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/admin/users",
            Some(json!({ "email": "ADA@example.com", "role": "user" })),
            Some("token-admin"),
            "203.0.113.58",
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(error_code(&body), "CONFLICT");

    let (status, _, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/admin/users",
            Some(json!({ "email": "bukan-email", "role": "user" })),
            Some("token-admin"),
            "203.0.113.59",
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(error_code(&body), "VALIDATION_FAILED");
}

#[tokio::test]
async fn admin_can_reset_password_and_sessions_are_revoked() {
    let repo = FakeRepo::default();
    let admin_id = repo.add_user("admin@example.com", Role::Admin, true);
    let user_id = repo.add_user("user@example.com", Role::User, true);
    repo.add_session(admin_id, "token-admin", SessionScope::Full);
    repo.add_session(user_id, "token-user", SessionScope::Full);
    let app = router(repo.clone());

    let (status, _, body) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/admin/users/{user_id}/reset-password"),
            None,
            Some("token-admin"),
            "203.0.113.60",
        ),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    let temporary_password = body["temporary_password"]
        .as_str()
        .expect("temporary_password")
        .to_string();
    assert_eq!(temporary_password.chars().count(), 20);
    assert_eq!(body["user"]["must_change_password"], true);
    assert_eq!(repo.session_count(user_id), 0);

    let user = repo.user(user_id);
    assert!(verify_password(&temporary_password, &user.password_hash));

    // Sesi lama pengguna tidak berlaku lagi.
    let (old_status, _, _) = send(
        &app,
        request(
            "GET",
            "/api/v1/auth/me",
            None,
            Some("token-user"),
            "203.0.113.61",
        ),
    )
    .await;
    assert_eq!(old_status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn last_admin_cannot_be_demoted_or_disabled() {
    let repo = FakeRepo::default();
    let admin_id = repo.add_user("admin@example.com", Role::Admin, true);
    repo.add_session(admin_id, "token-admin", SessionScope::Full);
    let app = router(repo.clone());

    let (status, _, body) = send(
        &app,
        request(
            "PATCH",
            &format!("/api/v1/admin/users/{admin_id}/role"),
            Some(json!({ "role": "user" })),
            Some("token-admin"),
            "203.0.113.62",
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error_code(&body), "RULE_VIOLATION");
    assert_eq!(repo.user(admin_id).role, Role::Admin);

    let (status, _, body) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/admin/users/{admin_id}/disable"),
            None,
            Some("token-admin"),
            "203.0.113.63",
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error_code(&body), "RULE_VIOLATION");
    assert!(repo.user(admin_id).active);

    // Dengan admin kedua, aksi yang sama diizinkan.
    let second_admin = repo.add_user("admin2@example.com", Role::Admin, true);
    repo.add_session(second_admin, "token-admin2", SessionScope::Full);

    let (status, _, body) = send(
        &app,
        request(
            "PATCH",
            &format!("/api/v1/admin/users/{admin_id}/role"),
            Some(json!({ "role": "user" })),
            Some("token-admin2"),
            "203.0.113.64",
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["user"]["role"], "user");
    assert_eq!(repo.user(admin_id).role, Role::User);
    assert_eq!(repo.session_count(admin_id), 0);

    let (status, _, body) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/admin/users/{admin_id}/disable"),
            None,
            Some("token-admin2"),
            "203.0.113.65",
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["user"]["status"], "disabled");
}

#[tokio::test]
async fn admin_can_enable_user_and_revoke_sessions_on_disable() {
    let repo = FakeRepo::default();
    let admin_id = repo.add_user("admin@example.com", Role::Admin, true);
    let user_id = repo.add_user("user@example.com", Role::User, true);
    repo.add_session(admin_id, "token-admin", SessionScope::Full);
    repo.add_session(user_id, "token-user", SessionScope::Full);
    let app = router(repo.clone());

    let (status, _, body) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/admin/users/{user_id}/disable"),
            None,
            Some("token-admin"),
            "203.0.113.66",
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["user"]["status"], "disabled");
    assert_eq!(repo.session_count(user_id), 0);

    // Akun nonaktif tidak bisa login.
    let (login_status, _, login_body) = login(&app, "user@example.com", USER_PASSWORD).await;
    assert_eq!(login_status, StatusCode::UNAUTHORIZED);
    assert_eq!(login_body["error"]["message"], "Email atau password salah");

    let (status, _, body) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/admin/users/{user_id}/enable"),
            None,
            Some("token-admin"),
            "203.0.113.67",
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["user"]["status"], "active");

    let (login_status, _, _) = login(&app, "user@example.com", USER_PASSWORD).await;
    assert_eq!(login_status, StatusCode::OK);
}

#[tokio::test]
async fn audit_logs_record_admin_actions_without_secrets() {
    let repo = FakeRepo::default();
    let admin_id = repo.add_user("admin@example.com", Role::Admin, true);
    repo.add_session(admin_id, "token-admin", SessionScope::Full);
    let app = router(repo.clone());

    let (status, _, created) = send(
        &app,
        request(
            "POST",
            "/api/v1/admin/users",
            Some(json!({ "email": "baru@example.com", "role": "user" })),
            Some("token-admin"),
            "203.0.113.68",
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let new_user_id = created["user"]["id"].as_str().expect("id").to_string();

    send(
        &app,
        request(
            "POST",
            &format!("/api/v1/admin/users/{new_user_id}/disable"),
            None,
            Some("token-admin"),
            "203.0.113.69",
        ),
    )
    .await;

    let (status, _, body) = send(
        &app,
        request(
            "GET",
            "/api/v1/admin/audit-logs",
            None,
            Some("token-admin"),
            "203.0.113.70",
        ),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    let logs = body["logs"].as_array().expect("logs");
    assert_eq!(logs.len(), 2);
    assert!(logs.iter().any(|log| log["action"] == "user.create"));
    assert!(logs.iter().any(|log| log["action"] == "user.disable"));
    assert_eq!(logs[0]["actor_email"], "admin@example.com");

    let serialized = body.to_string();
    assert!(!serialized.contains(
        created["temporary_password"]
            .as_str()
            .expect("temporary_password")
    ));
    assert!(!serialized.contains("password_hash"));

    // Filter action.
    let (status, _, filtered) = send(
        &app,
        request(
            "GET",
            "/api/v1/admin/audit-logs?action=user.create",
            None,
            Some("token-admin"),
            "203.0.113.71",
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(filtered["logs"].as_array().expect("logs").len(), 1);

    // Timestamp tidak valid ditolak.
    let (status, _, body) = send(
        &app,
        request(
            "GET",
            "/api/v1/admin/audit-logs?from=kemarin",
            None,
            Some("token-admin"),
            "203.0.113.72",
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(error_code(&body), "VALIDATION_FAILED");

    let actions = repo.audit_actions();
    assert_eq!(actions, vec!["user.create", "user.disable"]);
}

#[tokio::test]
async fn disabling_missing_user_returns_not_found() {
    let repo = FakeRepo::default();
    let admin_id = repo.add_user("admin@example.com", Role::Admin, true);
    repo.add_session(admin_id, "token-admin", SessionScope::Full);
    let app = router(repo);

    let (status, _, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/admin/users/00000000-0000-0000-0000-000000000000/disable",
            None,
            Some("token-admin"),
            "203.0.113.73",
        ),
    )
    .await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(error_code(&body), "NOT_FOUND");
}
