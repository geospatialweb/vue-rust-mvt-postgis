#[cfg(test)]
pub mod postgres {
    use sqlx::{Error as DatabaseError, PgPool};
    use std::{io::Error as IOError, num::ParseIntError};
    use testcontainers_modules::{
        postgres::Postgres,
        testcontainers::{ContainerAsync, ImageExt, TestcontainersError, runners::AsyncRunner},
    };
    use thiserror::Error;
    use tokio::fs;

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
        let container = create_container(env).await?;
        let dsn = create_dsn(env, &container).await?;
        let test_pool = create_connection(&dsn).await?;
        Ok(test_pool)
    }

    /// Create a Postgres Docker container.
    async fn create_container(env: &Env) -> Result<ContainerAsync<Postgres>, Error> {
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
    async fn create_dsn(env: &Env, container: &ContainerAsync<Postgres>) -> Result<String, Error> {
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
    async fn create_connection(dsn: &str) -> Result<PgPool, Error> {
        let connection = PgPool::connect(dsn).await?;
        Ok(connection)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::{
            model::User,
            password::TextPassword,
            query,
            repository::{QuerySQL, Repository},
        };

        #[tokio::test]
        async fn testcontainers_ok() {
            let role = "user";
            let username = String::from("foo@bar.com");
            let password = "secretPassword";
            let text_password = TextPassword::new(password);
            let sql = Repository::insert_user_sql();
            let test_pool = get_test_pool().await.unwrap();
            let repo = Repository::new(&test_pool, &sql);
            let mut user = User::new(&Some(&username), &Some(&text_password), role);
            let result = query::insert_user(&repo, &user).await;
            user = User::new(&Some(&username), &None, "");
            assert_eq!(result.unwrap(), user);
        }
    }
}
