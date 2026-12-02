//! Token sesi opaque.
//!
//! Token mentah hanya dikirim ke klien lewat cookie. Database menyimpan
//! SHA-256 dari token; token berentropi 256 bit sehingga hash cepat sudah cukup
//! (berbeda dari password yang entropinya rendah).

use sha2::{Digest, Sha256};

pub const TOKEN_BYTES: usize = 32;

pub fn hash_token(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

/// Perbandingan byte konstan-waktu untuk hash token. Perbedaan panjang tidak
/// dianggap rahasia karena hash SHA-256 selalu 32 byte.
pub fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }

    left.iter()
        .zip(right)
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}

/// Token 32 byte dari CSPRNG, dikodekan heksadesimal (64 karakter).
pub struct SessionToken(String);

impl SessionToken {
    pub fn generate() -> Self {
        Self(hex::encode(rand::random::<[u8; TOKEN_BYTES]>()))
    }

    pub fn expose(&self) -> &str {
        &self.0
    }

    pub fn hash(&self) -> Vec<u8> {
        hash_token(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_is_wide_and_hashed_stably() {
        let token = SessionToken::generate();

        assert_eq!(token.expose().len(), TOKEN_BYTES * 2);
        assert_eq!(token.hash().len(), 32);
        assert_eq!(token.hash(), hash_token(token.expose()));
    }

    #[test]
    fn two_tokens_differ() {
        assert_ne!(
            SessionToken::generate().expose(),
            SessionToken::generate().expose()
        );
    }

    #[test]
    fn constant_time_equality_compares_content_and_length() {
        assert!(constant_time_eq(&[1, 2, 3], &[1, 2, 3]));
        assert!(!constant_time_eq(&[1, 2, 3], &[1, 2, 4]));
        assert!(!constant_time_eq(&[1, 2], &[1, 2, 3]));
    }
}
