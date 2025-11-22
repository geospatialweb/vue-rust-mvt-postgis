use serde::Deserialize;
use std::sync::OnceLock;
use tracing::info;

use crate::{errors::AppError, types::AppResult};

static ENV: OnceLock<Env> = OnceLock::new();

/// Environment variables parsed from the .env file.
#[derive(Debug, Deserialize, PartialEq)]
pub struct Env {
    pub admin_path_prefix: String,
    pub api_path_prefix: String,
    pub app_env: String,
    pub cert: String,
    pub credentials_path_prefix: String,
    pub delete_user_endpoint: String,
    pub dev_env: String,
    pub dev_server_host: String,
    pub get_geojson_endpoint: String,
    pub get_jwt_endpoint: String,
    pub get_mapbox_access_token_endpoint: String,
    pub get_user_endpoint: String,
    pub hash_salt: String,
    pub jwt_audience: String,
    pub jwt_claims: String,
    pub jwt_expiry: String,
    pub jwt_issuer: String,
    pub jwt_secret: String,
    pub key: String,
    pub login_endpoint: String,
    pub mapbox_access_token: String,
    pub mapbox_access_token_test: String,
    pub postgres_dsn: String,
    pub postgres_test_container: String,
    pub postgres_test_container_init_sql: String,
    pub postgres_test_container_port: String,
    pub postgres_test_container_tag: String,
    pub postgres_test_dsn: String,
    pub prod_env: String,
    pub prod_server_host: String,
    pub register_endpoint: String,
    pub server_port: String,
    pub table_layers: String,
    pub update_password_endpoint: String,
    pub validate_user_endpoint: String,
}

impl Env {
    /// Get a static lifetime [`ENV`] reference.
    pub fn get_env() -> &'static Env {
        ENV.get().unwrap()
    }

    /// Set a static lifetime [`ENV`].
    pub fn set_env() -> AppResult {
        let env = create_env()?;
        ENV.set(env).ok();
        Ok(())
    }
}

/// Deserialize the .env file in rhe root directory into a [`ENV`] struct.
fn create_env() -> Result<Env, Box<AppError>> {
    let env = envy::from_env::<Env>().map_err(|err| Box::new(AppError::Env(err)))?;
    info!("env ok");
    Ok(env)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_env_ok() {
        let result = Env::set_env();
        assert!(result.is_ok());
    }

    #[test]
    fn get_env_ok() {
        let env = ENV.get().unwrap();
        let result = Env::get_env();
        assert_eq!(result, env);
    }
}
