#[cfg(test)]
pub mod postgres {
    use sqlx::{Error as DatabaseError, PgPool};
    use std::{io::Error as IOError, num::ParseIntError};
    use testcontainers::{
        ContainerAsync, GenericImage, ImageExt, TestcontainersError,
        core::{ContainerPort, WaitFor},
        runners::AsyncRunner,
    };
    use thiserror::Error;
    use tokio::{
        fs,
        time::{Duration, sleep},
    };

    use crate::env::Env;

    /// Error types for creating a Postgres testcontainer and a PgPool connection.
    #[derive(Debug, Error)]
    pub enum Error {
        #[error("database error: {0}")]
        Database(#[from] DatabaseError),

        #[error("io error: {0}")]
        IO(#[from] IOError),

        #[error("parse int error: {0}")]
        ParseInt(#[from] ParseIntError),

        #[error("testcontainers error: {0}")]
        Testcontainers(#[from] TestcontainersError),
    }

    /// Get Postgres pool connection resident within a temporary Docker container for testing purposes.
    pub async fn get_test_pool() -> Result<PgPool, Error> {
        let env = Env::get_env();
        let port = env.postgres_test_container_port.parse::<u16>()?; // 5432
        let container = create_container(env, &port).await?;
        let dsn = create_dsn(&container, &port).await?;
        let test_pool = create_connection(env, &dsn).await?;
        Ok(test_pool)
    }

    /// Create a Postgres Docker container.
    async fn create_container(env: &Env, port: &u16) -> Result<ContainerAsync<GenericImage>, Error> {
        let container_port = ContainerPort::from(port.to_owned());
        // let entrypoint = fs::read_to_string(&env.postgres_test_container_entrypoint).await?; // ../postgis/migration.sql
        let entrypoint = fs::read_to_string("./users.sql").await?;
        // let container = GenericImage::new(&env.postgres_test_container, &env.postgres_test_container_tag)
        let container = GenericImage::new("postgis/postgis", "16-3.5-alpine")
            .with_exposed_port(container_port)
            .with_wait_for(WaitFor::message_on_stdout(
                "database system is ready to accept connections",
            ))
            .with_entrypoint(&entrypoint)
            .with_env_var("POSTGRES_DB", &env.postgres_db)
            .with_env_var("POSTGRES_PASSWORD", &env.postgres_password)
            .with_env_var("POSTGRES_USER", &env.postgres_user)
            .start()
            .await?;
        Ok(container)
    }

    /// Create a PgPool connection dsn.
    async fn create_dsn(container: &ContainerAsync<GenericImage>, port: &u16) -> Result<String, Error> {
        let host = container.get_host().await?;
        let host_port = container.get_host_port_ipv4(port.to_owned()).await?;
        let dsn = format!(
            "postgres://postgres:postgres@{}:{}/postgres?sslmode=disable",
            &host, &host_port
        );
        Ok(dsn)
    }

    /// Create a PgPool connection.
    async fn create_connection(env: &Env, dsn: &str) -> Result<PgPool, Error> {
        let seconds = env.postgres_test_container_sleep.parse::<u64>()?; // 5
        sleep(Duration::from_secs(seconds)).await;
        let connection = PgPool::connect(dsn).await?;
        Ok(connection)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::{
            model::User,
            query,
            repository::{QuerySQL, Repository},
        };

        #[tokio::test]
        async fn testcontainers_ok() {
            let role = "user";
            let username = String::from("foo@bar.com");
            let sql = Repository::get_user_sql();
            let test_pool = get_test_pool().await.unwrap();
            let repo = Repository::new(&test_pool, &sql);
            let mut user = User::new(&Some(&username), &None, "");
            let result = query::get_user(&repo, &user).await;
            user = User::new(&Some(&username), &None, role);
            assert!(result.is_ok());
            assert_eq!(result.unwrap(), user);
        }
    }
}
