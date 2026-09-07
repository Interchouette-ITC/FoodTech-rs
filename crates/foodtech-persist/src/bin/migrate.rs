//! Apply embedded `SQLx` migrations using `DATABASE_URL`.

use foodtech_persist::migrate_from_env;

#[tokio::main]
async fn main() -> Result<(), foodtech_persist::PersistError> {
    migrate_from_env().await?;
    println!("migrations applied");
    Ok(())
}
