//! Hashing password dengan Argon2id.
//!
//! Aturan proyek (AGENTS.md):
//! - Argon2id, PHC string, `m=19456 KiB, t=2, p=1`
//! - salt acak 16 byte per pengguna
//! - rehash saat login bila parameter tersimpan lebih lemah
//! - password tidak pernah di-log

use argon2::{
    password_hash::{phc::PasswordHash, PasswordHasher, PasswordVerifier},
    Algorithm, Argon2, Params, Version,
};

use crate::error::DomainError;

pub const MIN_PASSWORD_LEN: usize = 12;
pub const MAX_PASSWORD_LEN: usize = 128;

pub const ARGON2_MEMORY_KIB: u32 = 19_456;
pub const ARGON2_TIME_COST: u32 = 2;
pub const ARGON2_PARALLELISM: u32 = 1;

/// Alfabet tanpa karakter ambigu (tanpa `l`, `o`, `0`, `1`). Panjang 32 supaya
/// pemetaan byte -> indeks tidak bias.
const TEMP_PASSWORD_ALPHABET: &[u8; 32] = b"abcdefghijkmnpqrstuvwxyz23456789";
const TEMP_PASSWORD_LEN: usize = 20;

fn random_bytes<const N: usize>() -> [u8; N] {
    rand::random()
}

fn hasher() -> Result<Argon2<'static>, DomainError> {
    let params = Params::new(
        ARGON2_MEMORY_KIB,
        ARGON2_TIME_COST,
        ARGON2_PARALLELISM,
        None,
    )
    .map_err(|_| DomainError::PasswordHash)?;

    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
}

pub fn validate_password(password: &str) -> Result<(), DomainError> {
    let len = password.chars().count();

    if len < MIN_PASSWORD_LEN {
        return Err(DomainError::PasswordTooShort {
            min: MIN_PASSWORD_LEN,
        });
    }

    if len > MAX_PASSWORD_LEN {
        return Err(DomainError::PasswordTooLong {
            max: MAX_PASSWORD_LEN,
        });
    }

    Ok(())
}

pub fn hash_password(password: &str) -> Result<String, DomainError> {
    validate_password(password)?;

    let salt = random_bytes::<16>();

    let hash = hasher()?
        .hash_password_with_salt(password.as_bytes(), &salt)
        .map_err(|_| DomainError::PasswordHash)?;

    Ok(hash.to_string())
}

/// Verifikasi password. Mengembalikan `false` untuk PHC yang rusak, bukan error,
/// supaya jalur login tetap seragam.
pub fn verify_password(password: &str, phc: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(phc) else {
        return false;
    };

    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

/// `true` bila hash tersimpan memakai algoritma atau parameter yang lebih lemah
/// dari konfigurasi saat ini, sehingga perlu di-hash ulang setelah login sukses.
pub fn needs_rehash(phc: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(phc) else {
        return true;
    };

    if parsed.algorithm.as_str() != "argon2id" {
        return true;
    }

    let read = |key: &str| -> Option<u32> { parsed.params.get_str(key)?.parse().ok() };

    read("m") != Some(ARGON2_MEMORY_KIB)
        || read("t") != Some(ARGON2_TIME_COST)
        || read("p") != Some(ARGON2_PARALLELISM)
}

/// Password sementara untuk akun yang dibuat admin. Ditampilkan sekali, lalu
/// hanya hash-nya yang disimpan.
pub fn generate_temporary_password() -> String {
    let bytes = random_bytes::<TEMP_PASSWORD_LEN>();

    bytes
        .iter()
        .map(|byte| TEMP_PASSWORD_ALPHABET[(byte % 32) as usize] as char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_then_verify_roundtrip() {
        let password = "kata-sandi-yang-panjang";
        let phc = hash_password(password).expect("hash");

        assert!(phc.starts_with("$argon2id$"));
        assert!(verify_password(password, &phc));
        assert!(!verify_password("password-lain-yang-panjang", &phc));
    }

    #[test]
    fn rejects_short_password() {
        let err = hash_password("pendek").unwrap_err();

        assert_eq!(err, DomainError::PasswordTooShort { min: 12 });
    }

    #[test]
    fn fresh_hash_does_not_need_rehash() {
        let phc = hash_password("kata-sandi-yang-panjang").expect("hash");

        assert!(!needs_rehash(&phc));
    }

    #[test]
    fn broken_hash_needs_rehash() {
        assert!(needs_rehash("bukan-phc"));
    }

    #[test]
    fn temporary_password_has_expected_shape() {
        let password = generate_temporary_password();

        assert_eq!(password.chars().count(), TEMP_PASSWORD_LEN);
        assert!(password
            .chars()
            .all(|c| TEMP_PASSWORD_ALPHABET.contains(&(c as u8))));
    }
}
