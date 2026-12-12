use syntara_core::prelude::*;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::SaltString;
use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey};

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub exp: usize,
}

// ── SQL Database (postgres) via sqlx ──

pub async fn register(Json(body): Json<RegisterRequest>) -> Result<Json<JsonValue>, StatusCode> {
    let conn_string = std::env::var("DB_CONNECTION_STRING").unwrap_or_default();

    let salt = SaltString::generate(&mut OsRng);
    let password_hash = Argon2::default()
        .hash_password(body.password.as_bytes(), &salt)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .to_string();

    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .connect(&conn_string)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let row = sqlx::query_as::<_, (i64,)>(
        "INSERT INTO users (name, email, password, created_at, updated_at) VALUES ($1, $2, $3, NOW(), NOW()) RETURNING id"
    )
    .bind(&body.name)
    .bind(&body.email)
    .bind(&password_hash)
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::CONFLICT)?;

    let user_id = row.0.to_string();

    let token = generate_jwt(&user_id, &body.email)?;

    Ok(Json(json!({
        "token": token,
        "user": { "id": user_id, "name": body.name, "email": body.email }
    })))
}

pub async fn login(Json(body): Json<LoginRequest>) -> Result<Json<JsonValue>, StatusCode> {
    let conn_string = std::env::var("DB_CONNECTION_STRING").unwrap_or_default();

    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .connect(&conn_string)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let row = sqlx::query_as::<_, (i64, String, String, String)>(
        "SELECT id, name, email, password FROM users WHERE email = $1"
    )
    .bind(&body.email)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::UNAUTHORIZED)?;

    let (uid, user_name, user_email, stored_hash) = row;

    let parsed_hash = PasswordHash::new(&stored_hash)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Argon2::default()
        .verify_password(body.password.as_bytes(), &parsed_hash)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    let user_id = uid.to_string();
    let token = generate_jwt(&user_id, &user_email)?;

    Ok(Json(json!({
        "token": token,
        "user": { "id": user_id, "name": user_name, "email": user_email }
    })))
}

pub async fn me(req: axum::http::Request<axum::body::Body>) -> Result<Json<JsonValue>, StatusCode> {
    let auth_header = req.headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let secret = std::env::var("APP_KEY").unwrap_or_else(|_| "secret".into());
    let token_data = decode::<Claims>(
        auth_header,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| StatusCode::UNAUTHORIZED)?;

    Ok(Json(json!({
        "user": {
            "id": token_data.claims.sub,
            "email": token_data.claims.email
        }
    })))
}

fn generate_jwt(user_id: &str, email: &str) -> Result<String, StatusCode> {
    let secret = std::env::var("APP_KEY").unwrap_or_else(|_| "secret".into());
    let expiry_hours: u64 = std::env::var("JWT_EXPIRY_HOURS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(24);

    let claims = Claims {
        sub: user_id.to_string(),
        email: email.to_string(),
        exp: (chrono::Utc::now() + chrono::Duration::hours(expiry_hours as i64)).timestamp() as usize,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
