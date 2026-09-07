//! Migrate then seed catalog + admin using `DATABASE_URL`.

use foodtech_persist::{DEFAULT_ADMIN_EMAIL, seed_from_env};

#[tokio::main]
async fn main() -> Result<(), foodtech_persist::PersistError> {
    seed_from_env().await?;
    println!("seed applied (admin email {DEFAULT_ADMIN_EMAIL})");
    Ok(())
}
