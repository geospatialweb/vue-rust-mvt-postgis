use sqlx::PgPool;

use crate::pool::Pool;

/// [`Repository`] struct with a PgPool connection pool.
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
    /// Return a default [`Repository`] implementation.
    fn default() -> Self {
        Self::new(Pool::get_pool())
    }
}
