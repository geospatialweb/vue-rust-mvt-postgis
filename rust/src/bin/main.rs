use tracing::error;

use lib::{env::Env, error::AppError, postgres::Postgres, server};

type AppResult = Result<(), AppError>;

#[tokio::main]
async fn main() -> AppResult {
    tracing_subscriber::fmt().init();
    set_env()?;
    let env = Env::get_env();
    set_pool(env).await?;
    set_server(env).await?;
    Ok(())
}

fn set_env() -> AppResult {
    dotenvy::dotenv()?;
    Env::set_env()?;
    Ok(())
}

async fn set_pool(env: &'static Env) -> AppResult {
    Postgres::set_pool(&env.postgres_dsn).await?;
    Ok(())
}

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
