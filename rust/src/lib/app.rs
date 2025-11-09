use salvo::async_trait;
use tracing::error;

use crate::{env::Env, errors::AppError, postgres::Postgres, server, traits::Main, types::AppResult};

/// [`App`] unit struct.
pub struct App;

#[async_trait]
impl Main for App {
    /// Load .env file.
    fn load_dotenv() -> AppResult {
        dotenvy::dotenv().map_err(|err| Box::new(AppError::Dotenv(err)))?;
        Ok(())
    }

    /// Set [`ENV`] struct with environmental variables from the .env file.
    fn set_env() -> AppResult {
        Env::set_env()?;
        Ok(())
    }

    /// Set [`Postgres`] pool connection.
    async fn set_pool() -> AppResult {
        let env = Env::get_env();
        Postgres::set_pool(&env.postgres_dsn).await?;
        Ok(())
    }

    /// Set development HTTP/2 server or production HTTPS/2 server.
    async fn set_server() -> AppResult {
        let env = Env::get_env();
        if env.app_env == env.dev_env {
            server::set_http_server(env).await?;
        } else if env.app_env == env.prod_env {
            server::set_https_server(env, &env.cert, &env.key).await?;
        } else {
            error!("app environment set incorrctly: {}", &env.app_env);
        }
        Ok(())
    }
}
