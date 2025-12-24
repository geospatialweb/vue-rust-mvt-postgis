use salvo::async_trait;
use tracing::error;

use crate::{
    env::Env,
    errors::AppError,
    pool::Pool,
    server::Server,
    traits::{EnvVar, Main},
    types::AppResult,
};

/// [`App`] unit struct.
pub struct App;

#[async_trait]
impl Main for App {
    /// Load the .env file.
    fn load_dotenv() -> AppResult {
        dotenvy::dotenv().map_err(|err| Box::new(AppError::Dotenv(err)))?;
        Ok(())
    }

    /// Set a static lifetime [`ENV`].
    fn set_env() -> AppResult {
        Env::set_env()?;
        Ok(())
    }

    /// Set a static lifetime [`POOL`] connection.
    async fn set_pool() -> AppResult {
        Pool::set_pool().await?;
        Ok(())
    }

    /// Set a [`HTTP/1.1`] development server or a [`HTTP/2`] production server with TLS.
    async fn set_server() -> AppResult {
        let env = App::get_env();
        if env.app_env == env.dev_env {
            Server::set_http_server().await?;
        } else if env.app_env == env.prod_env {
            Server::set_https_server().await?;
        } else {
            error!("app environment is set incorrctly: {}", &env.app_env);
        }
        Ok(())
    }
}

impl EnvVar for App {
    /// Set a static lifetime [`ENV`].
    fn get_env() -> &'static Env {
        Env::get_env()
    }
}
