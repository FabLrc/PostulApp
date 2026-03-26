use aes_gcm::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    Aes256Gcm, Nonce,
};
use anyhow::{anyhow, Result};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use sha2::{Digest, Sha256};

/// Chiffrement AES-256-GCM pour les données sensibles (ex: mots de passe SMTP).
/// La clé est dérivée du JWT_SECRET de l'application via SHA-256.
pub struct Encryptor {
    key: [u8; 32],
}

impl Encryptor {
    /// Crée un encrypteur en dérivant une clé 256-bit depuis le secret applicatif.
    pub fn new(app_secret: &str) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(app_secret.as_bytes());
        hasher.update(b"postulapp-email-encryption-v1");
        let key: [u8; 32] = hasher.finalize().into();
        Self { key }
    }

    /// Chiffre une chaîne en clair. Retourne `base64(nonce || ciphertext)`.
    pub fn encrypt(&self, plaintext: &str) -> Result<String> {
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| anyhow!("Encryption init failed: {}", e))?;
        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
        let ciphertext = cipher
            .encrypt(&nonce, plaintext.as_bytes())
            .map_err(|e| anyhow!("Encryption failed: {}", e))?;

        let mut combined = nonce.to_vec();
        combined.extend(ciphertext);
        Ok(BASE64.encode(combined))
    }

    /// Déchiffre une valeur produite par `encrypt`.
    pub fn decrypt(&self, encoded: &str) -> Result<String> {
        let data = BASE64
            .decode(encoded)
            .map_err(|e| anyhow!("Base64 decode failed: {}", e))?;

        if data.len() < 12 {
            return Err(anyhow!("Encrypted data too short"));
        }

        let (nonce_bytes, ciphertext) = data.split_at(12);
        let nonce = Nonce::from_slice(nonce_bytes);
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| anyhow!("Decryption init failed: {}", e))?;
        let plaintext = cipher
            .decrypt(nonce, ciphertext)
            .map_err(|e| anyhow!("Decryption failed: {}", e))?;

        String::from_utf8(plaintext).map_err(|e| anyhow!("UTF-8 decode failed: {}", e))
    }
}
