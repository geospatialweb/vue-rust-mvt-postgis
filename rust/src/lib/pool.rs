use sqlx::PgPool;
use std::sync::OnceLock;
use tracing::info;

use crate::{errors::AppError, types::AppResult};

static POOL: OnceLock<PgPool> = OnceLock::new();

/// [`Pool`] unit struct.
pub struct Pool;

impl Pool {
    /// Get a static lifetime [`POOL`] reference.
    pub fn get_pool() -> &'static PgPool {
        POOL.get().expect("expected a static lifetime POOL reference")
    }

    /// Set a static lifetime [`POOL`].
    pub async fn set_pool(dsn: &str) -> AppResult {
        let pool = create_pool(dsn).await?;
        POOL.set(pool).ok();
        Ok(())
    }
}

/// Create a PgPool pool connection.
async fn create_pool(dsn: &str) -> Result<PgPool, Box<AppError>> {
    let pool = PgPool::connect(dsn)
        .await
        .map_err(|err| Box::new(AppError::Pool(err)))?;
    info!("pool connection ok");
    Ok(pool)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::Env;

    #[tokio::test]
    async fn set_pool_ok() {
        let env = Env::get_env();
        let dsn = &env.postgres_dsn;
        let result = Pool::set_pool(dsn).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn set_pool_err() {
        let env = Env::get_env();
        let dsn = &env.postgres_test_dsn;
        let result = Pool::set_pool(dsn).await;
        assert!(matches!(result, Err(_)));
    }
}
