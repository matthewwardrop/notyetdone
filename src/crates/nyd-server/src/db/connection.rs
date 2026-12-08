use std::time::Duration;
use diesel::connection::SimpleConnection;
use diesel::pg::PgConnection;
use diesel::prelude::*;
use diesel::r2d2::{ConnectionManager, CustomizeConnection, Pool, PooledConnection};
use diesel::sqlite::SqliteConnection;
use crate::ServerError;

diesel::define_sql_function!(fn lower(x: diesel::sql_types::Text) -> diesel::sql_types::Text);

#[derive(Debug)]
pub struct SqliteCustomizer;

impl CustomizeConnection<SqliteConnection, diesel::r2d2::Error> for SqliteCustomizer {
    fn on_acquire(&self, conn: &mut SqliteConnection) -> Result<(), diesel::r2d2::Error> {
        conn.batch_execute(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA busy_timeout = 5000;",
        )
        .map_err(diesel::r2d2::Error::QueryError)?;
        Ok(())
    }
}

#[derive(Clone)]
pub enum DbPool {
    Sqlite(Pool<ConnectionManager<SqliteConnection>>),
    Postgres(Pool<ConnectionManager<PgConnection>>),
}

pub enum DbConn {
    Sqlite(PooledConnection<ConnectionManager<SqliteConnection>>),
    Postgres(PooledConnection<ConnectionManager<PgConnection>>),
}

impl DbPool {
    pub fn get(&self) -> Result<DbConn, ServerError> {
        match self {
            DbPool::Sqlite(pool) => Ok(DbConn::Sqlite(
                pool.get().map_err(|e| ServerError::Database(e.to_string()))?,
            )),
            DbPool::Postgres(pool) => Ok(DbConn::Postgres(
                pool.get().map_err(|e| ServerError::Database(e.to_string()))?,
            )),
        }
    }

    pub fn is_postgres(&self) -> bool {
        matches!(self, DbPool::Postgres(_))
    }

    pub fn is_sqlite(&self) -> bool {
        matches!(self, DbPool::Sqlite(_))
    }
}

impl DbConn {
    pub fn is_postgres(&self) -> bool {
        matches!(self, DbConn::Postgres(_))
    }

    pub fn is_sqlite(&self) -> bool {
        matches!(self, DbConn::Sqlite(_))
    }

    pub fn batch_execute(&mut self, query: &str) -> QueryResult<()> {
        match self {
            DbConn::Sqlite(c) => c.batch_execute(query),
            DbConn::Postgres(c) => c.batch_execute(query),
        }
    }

    pub fn begin_transaction(&mut self) -> Result<(), ServerError> {
        self.batch_execute("BEGIN")
            .map_err(|e| ServerError::Database(e.to_string()))
    }

    pub fn commit_transaction(&mut self) -> Result<(), ServerError> {
        self.batch_execute("COMMIT")
            .map_err(|e| ServerError::Database(e.to_string()))
    }

    pub fn rollback_transaction(&mut self) -> Result<(), ServerError> {
        self.batch_execute("ROLLBACK")
            .map_err(|e| ServerError::Database(e.to_string()))
    }
}

pub struct TxGuard<'a> {
    conn: &'a mut DbConn,
    committed: bool,
}

impl<'a> TxGuard<'a> {
    pub fn new(conn: &'a mut DbConn) -> Result<Self, ServerError> {
        conn.begin_transaction()?;
        Ok(Self {
            conn,
            committed: false,
        })
    }

    pub fn commit(mut self) -> Result<(), ServerError> {
        self.committed = true;
        self.conn.commit_transaction()
    }
}

impl<'a> std::ops::Deref for TxGuard<'a> {
    type Target = DbConn;
    fn deref(&self) -> &DbConn {
        self.conn
    }
}

impl<'a> std::ops::DerefMut for TxGuard<'a> {
    fn deref_mut(&mut self) -> &mut DbConn {
        self.conn
    }
}

impl<'a> Drop for TxGuard<'a> {
    fn drop(&mut self) {
        if !self.committed {
            let _ = self.conn.rollback_transaction();
        }
    }
}

#[macro_export]
macro_rules! with_conn {
    ($conn:expr, $c:ident => $body:expr) => {
        match $conn {
            $crate::db::DbConn::Sqlite(ref mut $c) => $body,
            $crate::db::DbConn::Postgres(ref mut $c) => $body,
        }
    };
}

#[macro_export]
macro_rules! run_in_tx {
    ($conn:expr, $c:ident => $body:expr) => {
        match $conn {
            $crate::db::DbConn::Sqlite(ref mut conn) => {
                conn.transaction::<_, diesel::result::Error, _>(|$c| $body)
            }
            $crate::db::DbConn::Postgres(ref mut conn) => {
                conn.transaction::<_, diesel::result::Error, _>(|$c| $body)
            }
        }
    };
}

pub fn open_pool(path_or_url: &str) -> Result<DbPool, ServerError> {
    if path_or_url.starts_with("postgres://") || path_or_url.starts_with("postgresql://") {
        let manager = ConnectionManager::<PgConnection>::new(path_or_url);
        let max_size = std::env::var("NYD_MAX_CONNECTIONS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(15);
        let pool = Pool::builder()
            .max_size(max_size)
            .connection_timeout(Duration::from_secs(10))
            .build(manager)
            .map_err(|e| ServerError::Database(format!("Failed to connect to PostgreSQL: {e}")))?;
        {
            let mut conn = pool.get().map_err(|e| ServerError::Database(e.to_string()))?;
            crate::db::migrations::init_postgres_schema(&mut conn)?;
        }
        Ok(DbPool::Postgres(pool))
    } else {
        let sqlite_path = path_or_url.strip_prefix("sqlite://").unwrap_or(path_or_url);
        let manager = ConnectionManager::<SqliteConnection>::new(sqlite_path);
        let is_mem = sqlite_path == ":memory:" || sqlite_path.starts_with("file::memory:");
        let max_size = if is_mem {
            1
        } else {
            std::env::var("NYD_MAX_CONNECTIONS")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(8)
        };
        let pool = Pool::builder()
            .max_size(max_size)
            .connection_timeout(Duration::from_secs(10))
            .connection_customizer(Box::new(SqliteCustomizer))
            .build(manager)
            .map_err(|e| ServerError::Database(format!("Failed to connect to SQLite: {e}")))?;
        {
            let mut conn = pool.get().map_err(|e| ServerError::Database(e.to_string()))?;
            crate::db::migrations::init_sqlite_schema(&mut conn)?;
        }
        Ok(DbPool::Sqlite(pool))
    }
}
