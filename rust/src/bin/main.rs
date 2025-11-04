use tracing::error;

use lib::{env::Env, error::AppError, postgres::Postgres, server, types::AppResult};

#[tokio::main]
async fn main() -> AppResult {
    tracing_subscriber::fmt().init();
    set_dotenv()?;
    set_env()?;
    let env = Env::get_env();
    set_pool(env).await?;
    set_server(env).await?;
    Ok(())
}

/// Load .env file.
fn set_dotenv() -> AppResult {
    dotenvy::dotenv().map_err(|err| Box::new(AppError::Dotenv(err)))?;
    Ok(())
}

/// Set [`ENV`] struct with environmental variables from the .env file.
fn set_env() -> AppResult {
    Env::set_env()?;
    Ok(())
}

/// Set [`Postgres`] pool connection.
async fn set_pool(env: &'static Env) -> AppResult {
    Postgres::set_pool(&env.postgres_dsn).await?;
    Ok(())
}

/// Set development or production server.
async fn set_server(env: &'static Env) -> AppResult {
    if env.app_env == env.dev_env {
        server::set_http_server(env).await?;
    } else if env.app_env == env.prod_env {
        server::set_https_server(env, &env.cert, &env.key).await?;
    } else {
        error!("app environment set incorrctly: {}", &env.app_env);
    }
    Ok(())
}
