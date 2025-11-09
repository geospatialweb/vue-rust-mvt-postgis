use sqlx::PgPool;

use crate::postgres::Postgres;

/// [`Repository`] struct containing PgPool connection pool.
pub struct Repository {
    pub pool: PgPool,
}

impl Repository {
    /// Create a new [`Repository`].
    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.to_owned() }
    }
}

impl Default for Repository {
    /// Default [`Repository`] implementation.
    fn default() -> Self {
        Self::new(Postgres::get_pool())
    }
}
