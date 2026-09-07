//! Postgres persistence for FoodTech-rs (`SQLx` migrations and seeds).

use argon2::Argon2;
use password_hash::{PasswordHasher, SaltString};
use rand_core::OsRng;
use sqlx::postgres::PgPool;
use sqlx::postgres::PgPoolOptions;

/// SQL used by [`seed_catalog`] and `make db-seed`.
pub const CATALOG_SEED_SQL: &str = include_str!("../../../db/seeds/catalog.sql");

/// Default local admin email created by [`seed_admin_user`].
pub const DEFAULT_ADMIN_EMAIL: &str = "admin@foodtech.com";

/// Default local admin password (dev seed only).
pub const DEFAULT_ADMIN_PASSWORD: &str = "Admin123!";

/// Persistence / migrate errors.
#[derive(Debug, thiserror::Error)]
pub enum PersistError {
    /// `DATABASE_URL` is missing.
    #[error("DATABASE_URL is not set")]
    MissingDatabaseUrl,
    /// Database connectivity or query failure.
    #[error(transparent)]
    Sqlx(#[from] sqlx::Error),
    /// Migration runner failure.
    #[error(transparent)]
    Migrate(#[from] sqlx::migrate::MigrateError),
    /// Password hashing failure.
    #[error("password hash failed: {0}")]
    PasswordHash(String),
}

/// Applies embedded `SQLx` migrations against the given pool.
///
/// # Errors
///
/// Returns [`PersistError::Migrate`] when migration execution fails.
pub async fn migrate(pool: &PgPool) -> Result<(), PersistError> {
    sqlx::migrate!().run(pool).await?;
    Ok(())
}

/// Runs catalog seed SQL (`ON CONFLICT` / `WHERE NOT EXISTS`).
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] when a statement fails.
pub async fn seed_catalog(pool: &PgPool) -> Result<(), PersistError> {
    for statement in CATALOG_SEED_SQL.split(';') {
        let statement = statement.trim();
        if statement.is_empty() {
            continue;
        }
        sqlx::query(sqlx::AssertSqlSafe(statement.to_owned()))
            .execute(pool)
            .await?;
    }
    Ok(())
}

/// Ensures the default admin user exists with roles `Admin` and `Manager`.
///
/// # Errors
///
/// Returns [`PersistError`] when hashing or SQL fails.
pub async fn seed_admin_user(pool: &PgPool) -> Result<(), PersistError> {
    let existing: Option<(uuid::Uuid,)> =
        sqlx::query_as("SELECT id FROM app_user WHERE email = $1")
            .bind(DEFAULT_ADMIN_EMAIL)
            .fetch_optional(pool)
            .await?;
    if existing.is_some() {
        return Ok(());
    }

    let password_hash = hash_password(DEFAULT_ADMIN_PASSWORD)?;
    let user_id = uuid::Uuid::new_v4();
    sqlx::query(
        "INSERT INTO app_user (id, email, password_hash, first_name, last_name, company, email_confirmed)
         VALUES ($1, $2, $3, $4, $5, $6, TRUE)",
    )
    .bind(user_id)
    .bind(DEFAULT_ADMIN_EMAIL)
    .bind(password_hash)
    .bind("Admin")
    .bind("User")
    .bind("FoodTech")
    .execute(pool)
    .await?;

    for role_name in ["Admin", "Manager"] {
        sqlx::query(
            "INSERT INTO user_role (user_id, role_id)
             SELECT $1, id FROM role WHERE name = $2
             ON CONFLICT DO NOTHING",
        )
        .bind(user_id)
        .bind(role_name)
        .execute(pool)
        .await?;
    }
    Ok(())
}

/// Full seed: catalog SQL then admin user.
///
/// # Errors
///
/// Returns [`PersistError`] when any step fails.
pub async fn seed_all(pool: &PgPool) -> Result<(), PersistError> {
    seed_catalog(pool).await?;
    seed_admin_user(pool).await?;
    Ok(())
}

/// Connects with `DATABASE_URL` and runs embedded migrations.
///
/// # Errors
///
/// Returns [`PersistError`] when the URL is missing or migrations fail.
pub async fn migrate_from_env() -> Result<(), PersistError> {
    let pool = pool_from_env().await?;
    migrate(&pool).await
}

/// Connects with `DATABASE_URL`, migrates, then seeds.
///
/// # Errors
///
/// Returns [`PersistError`] when migrate or seed fails.
pub async fn seed_from_env() -> Result<(), PersistError> {
    let pool = pool_from_env().await?;
    migrate(&pool).await?;
    seed_all(&pool).await
}

/// Opens a pool from `DATABASE_URL`.
///
/// # Errors
///
/// Returns [`PersistError::MissingDatabaseUrl`] or [`PersistError::Sqlx`].
pub async fn pool_from_env() -> Result<PgPool, PersistError> {
    let url = std::env::var("DATABASE_URL").map_err(|_| PersistError::MissingDatabaseUrl)?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await?;
    Ok(pool)
}

fn hash_password(password: &str) -> Result<String, PersistError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|error| PersistError::PasswordHash(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_seed_sql_is_non_empty() {
        assert!(CATALOG_SEED_SQL.contains("planetary-mixer-pm-200"));
    }

    #[test]
    fn hash_password_produces_argon2_phc() {
        let hash = hash_password("Admin123!").expect("hash");
        assert!(hash.starts_with("$argon2"));
    }
}
