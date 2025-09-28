use dotenvy::dotenv;
use tracing::error;

use lib::{env::Env, postgres::Postgres, server};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().init();
    if let Err(err) = dotenv() {
        return error!("dotenv error: {}", &err);
    }
    if let Err(err) = Env::set_env() {
        return error!("env error: {}", &err);
    }
    let env = Env::get_env();
    if let Err(err) = Postgres::set_pool(&env.postgres_dsn).await {
        return error!("postgres error: {}", &err);
    }
    if env.app_env == env.dev_env {
        let host = format!("{}:{}", &env.dev_server_host, &env.server_port);
        if let Err(err) = server::set_http_server(env, &host).await {
            return error!("http server error: {}", &err);
        }
    } else if env.app_env == env.prod_env {
        let host = format!("{}:{}", &env.prod_server_host, &env.server_port);
        if let Err(err) = server::set_https_server(env, &host, &env.tls_cert, &env.tls_key).await {
            return error!("https server error: {}", &err);
        }
    } else {
        return error!("app environment set incorrctly: {}", &env.app_env);
    }
}
