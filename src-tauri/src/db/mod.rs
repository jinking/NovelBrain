pub mod pool;
pub mod schema;
pub mod operations;

use anyhow::Result;
pub use pool::{DbPool, create_pool};

pub struct Database {
    pub pool: DbPool,
}

impl Database {
    pub fn new() -> Result<Self> {
        let pool = create_pool()?;
        let conn = pool.get()?;
        schema::run_migrations(&conn)?;
        Ok(Self { pool })
    }

    pub fn conn(&self) -> r2d2::PooledConnection<r2d2_sqlite::SqliteConnectionManager> {
        self.pool.get().expect("Failed to get DB connection")
    }
}
