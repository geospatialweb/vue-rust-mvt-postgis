use lib::{app::App, traits::Main, types::AppResult};

#[tokio::main]
async fn main() -> AppResult {
    tracing_subscriber::fmt().init();
    App::load_dotenv()?;
    App::set_env()?;
    App::set_pool().await?;
    App::set_server().await?;
    Ok(())
}
