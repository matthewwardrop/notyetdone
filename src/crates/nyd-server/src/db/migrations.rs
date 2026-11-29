use diesel::pg::PgConnection;
use diesel::sqlite::SqliteConnection;
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};
use crate::ServerError;

pub const PG_MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations/postgres");
pub const SQLITE_MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations/sqlite");

pub fn init_postgres_schema(conn: &mut PgConnection) -> Result<(), ServerError> {
    conn.run_pending_migrations(PG_MIGRATIONS)
        .map_err(|e| ServerError::Database(format!("PostgreSQL migration failed: {e}")))?;
    Ok(())
}

pub fn init_sqlite_schema(conn: &mut SqliteConnection) -> Result<(), ServerError> {
    conn.run_pending_migrations(SQLITE_MIGRATIONS)
        .map_err(|e| ServerError::Database(format!("SQLite migration failed: {e}")))?;
    Ok(())
}
