use serde::Serialize;

use crate::env::Env;

/// Mapbox access token originally stored in .env file.
#[derive(Clone, Serialize)]
pub struct MapboxAccessToken {
    pub token: String,
}

impl MapboxAccessToken {
    /// Create new MapboxAccessToken.
    pub fn new(env: &'static Env) -> Self {
        Self {
            token: env.mapbox_access_token.to_owned(),
        }
    }
}
