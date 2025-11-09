use sqlx::PgPool;
use std::sync::OnceLock;
use tracing::info;

use crate::{errors::AppError, types::AppResult};

static POOL: OnceLock<PgPool> = OnceLock::new();

/// [`Postgres`] unit struct.
pub struct Postgres;

impl Postgres {
    /// Get Postgres pool connection from static [`POOL`] and return a PgPool static lifetime reference.
    pub fn get_pool() -> &'static PgPool {
        POOL.get().unwrap()
    }

    /// Set Postgres pool connection as a statix [`POOL`].
    pub async fn set_pool(dsn: &str) -> AppResult {
        let pool = PgPool::connect(dsn)
            .await
            .map_err(|err| Box::new(AppError::Database(err)))?;
        POOL.set(pool).ok();
        info!("postgres pool connection ok");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::Env;

    #[tokio::test]
    async fn set_pool_ok() {
        let env = Env::get_env();
        let dsn = &env.postgres_dsn;
        let result = Postgres::set_pool(dsn).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn set_pool_err() {
        let env = Env::get_env();
        let dsn = &env.postgres_test_dsn;
        let result = Postgres::set_pool(dsn).await;
        assert!(matches!(result, Err(_)));
    }
}
