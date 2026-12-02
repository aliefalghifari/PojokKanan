//! Rate limit login di memori proses.
//!
//! Tujuannya menahan tebak password berulang tanpa tabel tambahan. Batas
//! per-email dan per-IP dihitung terpisah dan hasilnya disatukan. Penghitung
//! per-email sengaja juga berjalan untuk email yang tidak terdaftar supaya
//! respons `429` tidak membocorkan keberadaan akun.
//!
//! Catatan: state hilang saat proses restart. Biasanya aplikasi berjalan
//! sebagai satu instance; bila nanti multi-instance, ganti dengan penyimpanan
//! bersama. Lockout persisten di tabel `users` tetap menjadi lapisan kedua.

use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

/// Jumlah kegagalan per email sebelum lockout pertama.
pub const EMAIL_FAILURE_THRESHOLD: u32 = 5;
/// Durasi lockout per email untuk lockout ke-1, ke-2, ke-3, dan seterusnya.
pub const EMAIL_LOCKOUT_MINUTES: [u64; 4] = [1, 5, 15, 60];

/// Jumlah kegagalan per IP sebelum lockout pertama.
pub const IP_FAILURE_THRESHOLD: u32 = 10;
/// Durasi lockout per IP untuk lockout ke-1, ke-2, dan seterusnya.
pub const IP_LOCKOUT_MINUTES: [u64; 3] = [5, 15, 60];

const FAILURE_WINDOW: Duration = Duration::from_secs(15 * 60);
const ESCALATION_WINDOW: Duration = Duration::from_secs(60 * 60);
const ENTRY_RETENTION: Duration = Duration::from_secs(24 * 60 * 60);
const MAX_ENTRIES: usize = 10_000;

#[derive(Debug, Clone)]
struct Entry {
    failures: u32,
    locked_until: Option<Instant>,
    last_lock_at: Option<Instant>,
    lock_count: usize,
    last_failure: Instant,
}

#[derive(Debug, Default)]
struct Inner {
    entries: HashMap<String, Entry>,
}

#[derive(Debug, Default)]
pub struct LoginRateLimiter {
    inner: Mutex<Inner>,
}

impl LoginRateLimiter {
    pub fn new() -> Self {
        Self::default()
    }

    /// `true` bila email atau IP sedang terkunci.
    pub fn is_limited(&self, email: &str, ip: &str) -> bool {
        let now = Instant::now();
        let inner = self.lock();

        Self::entry_limited(inner.entries.get(&email_key(email)), now)
            || Self::entry_limited(inner.entries.get(&ip_key(ip)), now)
    }

    /// Catat satu kegagalan login. Mengembalikan `true` bila email atau IP
    /// menjadi terkunci setelah kegagalan ini.
    pub fn record_failure(&self, email: &str, ip: &str) -> bool {
        let now = Instant::now();
        let mut inner = self.lock();

        let email_limited = Self::record(
            inner
                .entries
                .entry(email_key(email))
                .or_insert_with(|| Entry::new(now)),
            now,
            EMAIL_FAILURE_THRESHOLD,
            &EMAIL_LOCKOUT_MINUTES,
        );

        let ip_limited = Self::record(
            inner
                .entries
                .entry(ip_key(ip))
                .or_insert_with(|| Entry::new(now)),
            now,
            IP_FAILURE_THRESHOLD,
            &IP_LOCKOUT_MINUTES,
        );

        Self::maybe_prune(&mut inner.entries, now);

        email_limited || ip_limited
    }

    /// Login sukses menghapus penghitung untuk pasangan email/IP tersebut.
    pub fn record_success(&self, email: &str, ip: &str) {
        let mut inner = self.lock();
        inner.entries.remove(&email_key(email));
        inner.entries.remove(&ip_key(ip));
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn entry_limited(entry: Option<&Entry>, now: Instant) -> bool {
        entry
            .and_then(|entry| entry.locked_until)
            .is_some_and(|until| until > now)
    }

    fn record(entry: &mut Entry, now: Instant, threshold: u32, lockout_minutes: &[u64]) -> bool {
        if now.saturating_duration_since(entry.last_failure) > FAILURE_WINDOW {
            entry.failures = 0;
        }

        if entry
            .last_lock_at
            .is_some_and(|at| now.saturating_duration_since(at) > ESCALATION_WINDOW)
        {
            entry.lock_count = 0;
        }

        entry.failures += 1;
        entry.last_failure = now;

        if Self::entry_limited(Some(entry), now) {
            return true;
        }

        if entry.failures < threshold {
            return false;
        }

        let index = entry.lock_count.min(lockout_minutes.len() - 1);
        let minutes = lockout_minutes[index];

        entry.failures = 0;
        entry.lock_count += 1;
        entry.last_lock_at = Some(now);
        entry.locked_until = Some(now + Duration::from_secs(minutes * 60));

        true
    }

    fn maybe_prune(entries: &mut HashMap<String, Entry>, now: Instant) {
        if entries.len() <= MAX_ENTRIES {
            return;
        }

        entries.retain(|_, entry| {
            Self::entry_limited(Some(entry), now)
                || now.saturating_duration_since(entry.last_failure) < ENTRY_RETENTION
        });
    }
}

impl Entry {
    fn new(now: Instant) -> Self {
        Self {
            failures: 0,
            locked_until: None,
            last_lock_at: None,
            lock_count: 0,
            last_failure: now,
        }
    }
}

fn email_key(email: &str) -> String {
    format!("email:{}", email.trim().to_lowercase())
}

fn ip_key(ip: &str) -> String {
    format!("ip:{ip}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_locks_after_threshold_failures() {
        let limiter = LoginRateLimiter::new();
        let email = "user@example.com";
        let ip = "10.0.0.1";

        for _ in 0..EMAIL_FAILURE_THRESHOLD - 1 {
            assert!(!limiter.record_failure(email, ip));
        }

        assert!(limiter.record_failure(email, ip));
        assert!(limiter.is_limited(email, ip));
        assert!(limiter.is_limited("USER@example.com", "10.0.0.2"));
    }

    #[test]
    fn ip_locks_independently_of_email() {
        let limiter = LoginRateLimiter::new();
        let ip = "10.0.0.3";

        for index in 0..IP_FAILURE_THRESHOLD - 1 {
            assert!(!limiter.record_failure(&format!("user{index}@example.com"), ip));
        }

        assert!(limiter.record_failure("last@example.com", ip));
        assert!(limiter.is_limited("fresh@example.com", ip));
        assert!(!limiter.is_limited("fresh@example.com", "10.0.0.4"));
    }

    #[test]
    fn success_clears_counters() {
        let limiter = LoginRateLimiter::new();

        for _ in 0..EMAIL_FAILURE_THRESHOLD - 1 {
            limiter.record_failure("user@example.com", "10.0.0.5");
        }

        limiter.record_success("user@example.com", "10.0.0.5");

        assert!(!limiter.is_limited("user@example.com", "10.0.0.5"));
        assert!(!limiter.record_failure("user@example.com", "10.0.0.5"));
    }
}
