use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CryptoConfig {
    pub mode: String,
    pub kem: String,
    pub sign: String,
    pub cipher: String,
    pub key_rotation_days: u32,
}

impl Default for CryptoConfig {
    fn default() -> Self {
        Self {
            mode: "pqc-mlkem1024-mldsa87".into(),
            kem: "ml-kem-1024".into(),
            sign: "ml-dsa-87".into(),
            cipher: "aes-256-gcm".into(),
            key_rotation_days: 90,
        }
    }
}
