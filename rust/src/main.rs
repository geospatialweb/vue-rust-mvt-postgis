use lib::{app::App, env::Env, traits::Main, types::AppResult};

#[tokio::main]
async fn main() -> AppResult {
    tracing_subscriber::fmt().init();
    App::load_dotenv()?;
    App::set_env()?;
    let env = Env::get_env();
    App::set_pool(env).await?;
    App::set_server(env).await?;
    Ok(())
}
