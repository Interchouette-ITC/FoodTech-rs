//! Migrate then seed catalog (and optional admin from `ADMIN_EMAIL` / `ADMIN_PASSWORD`) using `DATABASE_URL`.

use foodtech_persist::seed_from_env;

#[tokio::main]
async fn main() -> Result<(), foodtech_persist::PersistError> {
    seed_from_env().await?;
    println!("seed applied");
    Ok(())
}
