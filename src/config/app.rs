use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub name: String,
    pub env: String,
    pub debug: bool,
    pub host: String,
    pub port: u16,
    pub log_level: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            name: "my-app".into(),
            env: "development".into(),
            debug: true,
            host: "127.0.0.1".into(),
            port: 3000,
            log_level: "info".into(),
        }
    }
}
