//! Postgres persistence for FoodTech-rs (`SQLx` migrations and seeds).

pub mod admin;
pub mod auth;
pub mod catalog;
pub mod me_contacts;
pub mod me_equipment;
pub mod me_manufacturer;

use sqlx::postgres::PgPool;
use sqlx::postgres::PgPoolOptions;

use crate::auth::hash_password;

/// SQL used by [`seed_catalog`] and `make db-seed`.
pub const CATALOG_SEED_SQL: &str = include_str!("../../../db/seeds/catalog.sql");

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
    /// Requested row was not found.
    #[error("{0}")]
    NotFound(String),
    /// Invalid input relative to persisted data.
    #[error("{0}")]
    Invalid(String),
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

fn resolve_admin_credentials(
    email: Option<&str>,
    password: Option<&str>,
) -> Option<(String, String)> {
    let email = email?.trim();
    let password = password?;
    if email.is_empty() || password.is_empty() {
        return None;
    }
    Some((email.to_owned(), password.to_owned()))
}

/// Ensures an initial admin user exists with roles `Admin` and `Manager` when
/// both `ADMIN_EMAIL` and `ADMIN_PASSWORD` are set in the environment.
///
/// Skips admin creation when either variable is unset or empty so no default
/// credential is ever shipped.
///
/// # Errors
///
/// Returns [`PersistError`] when hashing or SQL fails.
pub async fn seed_admin_user(pool: &PgPool) -> Result<(), PersistError> {
    let email = std::env::var("ADMIN_EMAIL").ok();
    let password = std::env::var("ADMIN_PASSWORD").ok();
    let Some((email, password)) = resolve_admin_credentials(email.as_deref(), password.as_deref())
    else {
        return Ok(());
    };

    let existing: Option<(uuid::Uuid,)> =
        sqlx::query_as("SELECT id FROM app_user WHERE email = $1")
            .bind(&email)
            .fetch_optional(pool)
            .await?;
    if existing.is_some() {
        return Ok(());
    }

    let password_hash = hash_password(&password)?;
    let user_id = uuid::Uuid::new_v4();
    sqlx::query(
        "INSERT INTO app_user (id, email, password_hash, first_name, last_name, company, email_confirmed)
         VALUES ($1, $2, $3, $4, $5, $6, TRUE)",
    )
    .bind(user_id)
    .bind(email)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_seed_sql_is_non_empty() {
        assert!(CATALOG_SEED_SQL.contains("planetary-mixer-pm-200"));
    }

    #[test]
    fn hash_password_produces_argon2_phc() {
        let hash = hash_password("sample-test-passphrase").expect("hash");
        assert!(hash.starts_with("$argon2"));
    }

    #[test]
    fn admin_credentials_require_both_non_empty() {
        assert_eq!(resolve_admin_credentials(None, None), None);
        assert_eq!(resolve_admin_credentials(Some("a@example.com"), None), None);
        assert_eq!(resolve_admin_credentials(None, Some("pw")), None);
        assert_eq!(resolve_admin_credentials(Some("   "), Some("pw")), None);
        assert_eq!(
            resolve_admin_credentials(Some("a@example.com"), Some("")),
            None
        );
        assert_eq!(
            resolve_admin_credentials(Some(" a@example.com "), Some("pw")),
            Some(("a@example.com".to_owned(), "pw".to_owned()))
        );
    }

    static ADMIN_ENV_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    fn dead_pool() -> PgPool {
        PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(std::time::Duration::from_millis(200))
            .connect_lazy("postgres://foodtech:foodtech@127.0.0.1:1/foodtech")
            .expect("lazy pool")
    }

    fn clear_admin_env() {
        // SAFETY: tests serialize env mutation with ADMIN_ENV_LOCK.
        unsafe {
            std::env::remove_var("ADMIN_EMAIL");
            std::env::remove_var("ADMIN_PASSWORD");
        }
    }

    #[tokio::test]
    async fn seed_admin_user_skips_when_credentials_unset() {
        let _guard = ADMIN_ENV_LOCK.lock().await;
        clear_admin_env();
        seed_admin_user(&dead_pool())
            .await
            .expect("skip without credentials");
    }

    #[tokio::test]
    async fn seed_admin_user_reports_dead_pool_when_credentials_set() {
        let _guard = ADMIN_ENV_LOCK.lock().await;
        // SAFETY: tests serialize env mutation with ADMIN_ENV_LOCK.
        unsafe {
            std::env::set_var("ADMIN_EMAIL", "admin@example.com");
            std::env::set_var("ADMIN_PASSWORD", "sample-test-passphrase");
        }
        let err = seed_admin_user(&dead_pool()).await.expect_err("dead pool");
        clear_admin_env();
        assert!(matches!(err, PersistError::Sqlx(_)));
    }
}
