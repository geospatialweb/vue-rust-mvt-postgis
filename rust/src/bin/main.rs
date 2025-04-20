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
    if let Err(err) = server::set_server(env).await {
        return error!("server error: {}", &err);
    }
}
