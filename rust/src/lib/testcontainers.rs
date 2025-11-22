use sqlx::PgPool;
use testcontainers_modules::{
    postgres::Postgres,
    testcontainers::{ContainerAsync, ImageExt, runners::AsyncRunner},
};

use crate::{env::Env, errors::TestcontainersError, types::TestcontainersResult};

/// Get a PgPool test pool connection enclosed within a temporary Docker container for testing purposes.
pub async fn get_test_pool() -> TestcontainersResult<PgPool> {
    let env = Env::get_env();
    let container = create_container(env).await?;
    let dsn = create_dsn(&container, env).await?;
    let test_pool = create_test_pool(&dsn).await?;
    Ok(test_pool)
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

/// Create a PgPool dsn.
async fn create_dsn(container: &ContainerAsync<Postgres>, env: &'static Env) -> TestcontainersResult<String> {
    let container_port = env
        .postgres_test_container_port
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
    let test_pool = PgPool::connect(dsn)
        .await
        .map_err(|err| Box::new(TestcontainersError::Pool(err)))?;
    Ok(test_pool)
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn get_test_pool_ok() {
        let test_pool = super::get_test_pool().await;
        assert!(test_pool.is_ok());
    }
}
