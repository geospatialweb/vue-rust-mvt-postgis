use sqlx::PgPool;
use testcontainers_modules::{
    postgres::Postgres,
    testcontainers::{ContainerAsync, ImageExt, runners::AsyncRunner},
};
use tokio::fs;

use crate::{env::Env, error::TestcontainerError};

type TestcontainerResult<T> = Result<T, TestcontainerError>;

/// Get Postgres pool connection resident within a temporary Docker container for testing purposes.
pub async fn get_test_pool() -> TestcontainerResult<PgPool> {
    let env = Env::get_env();
    let container = create_container(env).await?;
    let dsn = create_dsn(&container, &env.postgres_test_container_port).await?;
    let test_pool = PgPool::connect(&dsn).await?;
    Ok(test_pool)
}

/// Create a Postgres Docker container.
async fn create_container(env: &'static Env) -> TestcontainerResult<ContainerAsync<Postgres>> {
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
async fn create_dsn(container: &ContainerAsync<Postgres>, port: &str) -> TestcontainerResult<String> {
    let container_port = port.parse::<u16>()?;
    let host = container.get_host().await?;
    let host_port = container.get_host_port_ipv4(container_port).await?;
    let dsn = format!(
        "postgres://postgres:postgres@{}:{}/postgres?sslmode=disable",
        &host, &host_port
    );
    Ok(dsn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn get_test_pool_ok() {
        let test_pool = get_test_pool().await;
        assert!(test_pool.is_ok());
    }
}
