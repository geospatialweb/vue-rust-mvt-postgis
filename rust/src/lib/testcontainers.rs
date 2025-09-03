#[cfg(test)]
pub mod postgres {
    use sqlx::PgPool;
    use testcontainers_modules::{
        postgres::Postgres,
        testcontainers::{ContainerAsync, ImageExt, TestcontainersError, runners::AsyncRunner},
    };
    use thiserror::Error;
    use tokio::fs;

    use crate::env::Env;

    /// Error types.
    #[derive(Debug, Error)]
    pub enum Error {
        #[error("database error: {0}")]
        Database(#[from] sqlx::Error),

        #[error("io error: {0}")]
        IO(#[from] std::io::Error),

        #[error("parse int error: {0}")]
        ParseInt(#[from] std::num::ParseIntError),

        #[error("testcontainers error: {0}")]
        Testcontainers(#[from] TestcontainersError),
    }

    type TestcontainersResult<T> = Result<T, Error>;

    /// Get Postgres pool connection resident within a temporary Docker container for testing purposes.
    pub async fn get_test_pool() -> TestcontainersResult<PgPool> {
        let env = Env::get_env();
        let container = create_container(env).await?;
        let dsn = create_dsn(env, &container).await?;
        let test_pool = create_test_pool(&dsn).await?;
        Ok(test_pool)
    }

    /// Create a Postgres Docker container.
    async fn create_container(env: &'static Env) -> TestcontainersResult<ContainerAsync<Postgres>> {
        let init_sql = fs::read_to_string(&env.postgres_test_container_init_sql).await?;
        let container = Postgres::default()
            .with_init_sql(init_sql.into_bytes())
            .with_name(&env.postgres_test_container)
            .with_tag(&env.postgres_test_container_tag)
            .start()
            .await?;
        Ok(container)
    }

    /// Create a PgPool connection dsn.
    async fn create_dsn(env: &'static Env, container: &ContainerAsync<Postgres>) -> TestcontainersResult<String> {
        let port = env.postgres_test_container_port.parse::<u16>()?;
        let host = container.get_host().await?;
        let host_port = container.get_host_port_ipv4(port).await?;
        let dsn = format!(
            "postgres://postgres:postgres@{}:{}/postgres?sslmode=disable",
            &host, &host_port
        );
        Ok(dsn)
    }

    /// Create a PgPool connection.
    async fn create_test_pool(dsn: &str) -> TestcontainersResult<PgPool> {
        let test_pool = PgPool::connect(dsn).await?;
        Ok(test_pool)
    }

    mod tests {
        use super::*;

        #[tokio::test]
        async fn get_test_pool_ok() {
            let test_pool = get_test_pool().await;
            assert!(test_pool.is_ok());
        }
    }
}
