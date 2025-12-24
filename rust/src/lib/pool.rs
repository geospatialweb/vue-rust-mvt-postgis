use sqlx::PgPool;
use std::sync::OnceLock;
use tracing::info;

use crate::{env::Env, errors::AppError, traits::EnvVar, types::AppResult};

static POOL: OnceLock<PgPool> = OnceLock::new();

/// [`Pool`] struct with a PgPool pool connection.
pub struct Pool {
    pub pool: PgPool,
}

impl Pool {
    /// Get a static lifetime [`POOL`] reference.
    fn get_pool() -> &'static PgPool {
        POOL.get().unwrap()
    }

    /// Set a static [`POOL`] containing a PgPool pool connection.
    pub async fn set_pool() -> AppResult {
        let pool = create_pool().await?;
        POOL.set(pool).ok();
        Ok(())
    }
}

impl Default for Pool {
    /// Return a default [`Pool`] implementation.
    #[inline]
    fn default() -> Self {
        let pool = Self::get_pool().to_owned();
        Self { pool }
    }
}

impl EnvVar for Pool {
    /// Set a static lifetime [`ENV`].
    fn get_env() -> &'static Env {
        Env::get_env()
    }
}

/// Create a PgPool pool connection.
async fn create_pool() -> Result<PgPool, Box<AppError>> {
    let env = Pool::get_env();
    let pool = PgPool::connect(&env.postgres_dsn)
        .await
        .map_err(|err| Box::new(AppError::Pool(err)))?;
    info!("pool connection ok");
    Ok(pool)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn set_pool_ok() {
        let result = Pool::set_pool().await;
        assert!(result.is_ok());
    }
}
