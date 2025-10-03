use tracing::error;

use lib::{env::Env, error::AppError, postgres::Postgres, server};

type AppResult = Result<(), AppError>;

#[tokio::main]
async fn main() -> AppResult {
    tracing_subscriber::fmt().init();
    set_env()?;
    set_pool().await?;
    set_server().await?;
    Ok(())
}

fn set_env() -> AppResult {
    dotenvy::dotenv()?;
    Env::set_env()?;
    Ok(())
}

async fn set_pool() -> AppResult {
    let env = Env::get_env();
    Postgres::set_pool(&env.postgres_dsn).await?;
    Ok(())
}

async fn set_server() -> AppResult {
    let env = Env::get_env();
    if env.app_env == env.dev_env {
        let host = format!("{}:{}", &env.dev_server_host, &env.server_port);
        server::set_http_server(env, &host).await?;
    } else if env.app_env == env.prod_env {
        let host = format!("{}:{}", &env.prod_server_host, &env.server_port);
        server::set_https_server(env, &host, &env.tls_cert, &env.tls_key).await?;
    } else {
        error!("app environment set incorrctly: {}", &env.app_env);
    }
    Ok(())
}
