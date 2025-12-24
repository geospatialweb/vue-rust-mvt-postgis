use salvo::async_trait;
use sqlx::PgPool;
use testcontainers_modules::{
    postgres::Postgres,
    testcontainers::{ContainerAsync, ImageExt, runners::AsyncRunner},
};

use crate::{
    env::Env,
    errors::TestcontainersError,
    traits::{EnvVar, Testcontainer},
    types::TestcontainersResult,
};

/// [`Testcontainers`] unit struct.
pub struct Testcontainers;

#[async_trait]
impl Testcontainer for Testcontainers {
    /// Get a PgPool test pool connection enclosed within a temporary Docker container for testing purposes.
    async fn get_test_pool() -> TestcontainersResult<PgPool> {
        let env = Self::get_env();
        let container = create_container(env).await?;
        let dsn = create_dsn(&container, &env.postgres_test_container_port).await?;
        let pool = create_test_pool(&dsn).await?;
        Ok(pool)
    }
}

impl EnvVar for Testcontainers {
    /// Set a static lifetime [`ENV`].
    fn get_env() -> &'static Env {
        Env::get_env()
    }
}

/// Create a Postgres Docker container.
async fn create_container(env: &'static Env) -> TestcontainersResult<ContainerAsync<Postgres>> {
    let init_sql = tokio::fs::read_to_string(&env.postgres_test_container_init_sql)
        .await
        .map_err(|err| Box::new(TestcontainersError::Io(err)))?;
    let container = Postgres::default()
        .with_init_sql(init_sql.into_bytes())
        .with_name(&env.postgres_test_container)
        .with_tag(&env.postgres_test_container_tag)
        .start()
        .await
        .map_err(|err| Box::new(TestcontainersError::Testcontainers(err)))?;
    Ok(container)
}

/// Create a PgPool DSN.
async fn create_dsn(container: &ContainerAsync<Postgres>, port: &str) -> TestcontainersResult<String> {
    let container_port = port
        .parse::<u16>()
        .map_err(|err| Box::new(TestcontainersError::ParseInt(err)))?;
    let host = container
        .get_host()
        .await
        .map_err(|err| Box::new(TestcontainersError::Testcontainers(err)))?;
    let host_port = container
        .get_host_port_ipv4(container_port)
        .await
        .map_err(|err| Box::new(TestcontainersError::Testcontainers(err)))?;
    let dsn = format!(
        "postgres://postgres:postgres@{}:{}/postgres?sslmode=disable",
        &host, &host_port
    );
    Ok(dsn)
}

/// Create a PgPool test pool connection.
async fn create_test_pool(dsn: &str) -> TestcontainersResult<PgPool> {
    let pool = PgPool::connect(dsn)
        .await
        .map_err(|err| Box::new(TestcontainersError::Pool(err)))?;
    Ok(pool)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn get_test_pool_ok() {
        let pool = Testcontainers::get_test_pool().await;
        assert!(pool.is_ok());
    }
}
