use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub db_type: String,
    pub driver: String,
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: String,
    pub connection_string: String,
    pub pool_size: u32,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            db_type: "postgres".into(),
            driver: "postgres".into(),
            host: "127.0.0.1".into(),
            port: 5432,
            database: "my-app".into(),
            username: "syntara".into(),
            password: String::new(),
            connection_string: "postgres://{user}:{pass}@{host}:{port}/{db}".into(),
            pool_size: 10,
        }
    }
}
