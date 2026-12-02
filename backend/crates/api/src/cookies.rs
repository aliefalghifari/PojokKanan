//! Cookie sesi. Token hanya boleh keluar lewat `Set-Cookie` bertanda
//! `HttpOnly`; tidak ada endpoint yang mengembalikan token di body.

use axum::http::{header, HeaderMap};

use crate::config::Config;

pub fn session_token(headers: &HeaderMap, name: &str) -> Option<String> {
    let raw = headers.get(header::COOKIE)?.to_str().ok()?;

    raw.split(';').find_map(|pair| {
        let (key, value) = pair.trim().split_once('=')?;
        if key == name && !value.is_empty() {
            Some(value.to_string())
        } else {
            None
        }
    })
}

pub fn set_session_cookie(config: &Config, token: &str, max_age_seconds: i64) -> String {
    format!(
        "{}={}; {}; Max-Age={}",
        config.session_cookie_name,
        token,
        cookie_attributes(config),
        max_age_seconds.max(0)
    )
}

pub fn clear_session_cookie(config: &Config) -> String {
    format!(
        "{}=; {}; Max-Age=0; Expires=Thu, 01 Jan 1970 00:00:00 GMT",
        config.session_cookie_name,
        cookie_attributes(config)
    )
}

fn cookie_attributes(config: &Config) -> String {
    let mut attributes = String::from("Path=/; HttpOnly; SameSite=Lax");

    if config.cookie_secure {
        attributes.push_str("; Secure");
    }

    if let Some(domain) = &config.session_cookie_domain {
        attributes.push_str("; Domain=");
        attributes.push_str(domain);
    }

    attributes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> Config {
        Config {
            database_url: "postgres://localhost/postgres".to_string(),
            bind_addr: "127.0.0.1:0".to_string(),
            session_cookie_name: "session".to_string(),
            session_cookie_domain: None,
            session_ttl_hours: 168,
            cors_allowed_origin: "http://localhost:3000".to_string(),
            cookie_secure: false,
        }
    }

    #[test]
    fn reads_named_cookie() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            "tema=gelap; session=abc123; lain=x"
                .parse()
                .expect("header"),
        );

        assert_eq!(
            session_token(&headers, "session"),
            Some("abc123".to_string())
        );
        assert_eq!(session_token(&headers, "tidak-ada"), None);
    }

    #[test]
    fn dev_cookie_has_security_attributes_without_secure() {
        let cookie = set_session_cookie(&config(), "abc", 60);

        assert!(cookie.starts_with("session=abc; "));
        assert!(cookie.contains("HttpOnly"));
        assert!(cookie.contains("SameSite=Lax"));
        assert!(!cookie.contains("Secure"));
        assert!(cookie.contains("Max-Age=60"));
    }

    #[test]
    fn production_cookie_uses_secure_and_domain() {
        let mut config = config();
        config.session_cookie_name = "__Secure-session".to_string();
        config.session_cookie_domain = Some(".example.com".to_string());
        config.cookie_secure = true;

        let cookie = set_session_cookie(&config, "abc", 60);

        assert!(cookie.starts_with("__Secure-session=abc; "));
        assert!(cookie.contains("; Secure"));
        assert!(cookie.contains("; Domain=.example.com"));
    }

    #[test]
    fn clearing_cookie_expires_immediately() {
        let cookie = clear_session_cookie(&config());

        assert!(cookie.starts_with("session=; "));
        assert!(cookie.contains("Max-Age=0"));
    }
}
