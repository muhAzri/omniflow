use argon2::password_hash::{rand_core::OsRng, rand_core::RngCore, SaltString};
use argon2::password_hash::{PasswordHash, PasswordHasher as _, PasswordVerifier};
use argon2::Argon2;
use async_trait::async_trait;
use identity_application::ports::{PasswordHasher, PortError, TokenService};
use sha2::{Digest, Sha256};

/// Argon2id with the library's recommended parameters. Hashing is CPU bound,
/// so it runs on Tokio's blocking pool.
pub struct Argon2Hasher;

#[async_trait]
impl PasswordHasher for Argon2Hasher {
    async fn hash(&self, plain: &str) -> Result<String, PortError> {
        let plain = plain.to_owned();
        tokio::task::spawn_blocking(move || {
            let salt = SaltString::generate(&mut OsRng);
            Argon2::default()
                .hash_password(plain.as_bytes(), &salt)
                .map(|hash| hash.to_string())
                .map_err(|e| PortError::Unavailable(e.to_string()))
        })
        .await
        .map_err(|e| PortError::Unavailable(e.to_string()))?
    }

    async fn verify(&self, plain: &str, hash: &str) -> Result<bool, PortError> {
        let (plain, hash) = (plain.to_owned(), hash.to_owned());
        tokio::task::spawn_blocking(move || {
            let parsed =
                PasswordHash::new(&hash).map_err(|e| PortError::Unavailable(e.to_string()))?;
            Ok(Argon2::default()
                .verify_password(plain.as_bytes(), &parsed)
                .is_ok())
        })
        .await
        .map_err(|e| PortError::Unavailable(e.to_string()))?
    }
}

pub struct RandomTokenService;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

impl TokenService for RandomTokenService {
    fn generate(&self) -> String {
        let mut bytes = [0u8; 32];
        OsRng.fill_bytes(&mut bytes);
        hex(&bytes)
    }

    fn digest(&self, token: &str) -> String {
        hex(&Sha256::digest(token.as_bytes()))
    }
}
