use serde::Serialize;

/// [`MapboxAccessToken`] struct with a token field containing the mapbox access token value from the .env file.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MapboxAccessToken {
    token: String,
}

impl MapboxAccessToken {
    /// Create a new [`MapboxAccessToken`].
    pub fn new(token: &str) -> Self {
        Self {
            token: token.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::Env;

    #[test]
    fn new_mapbox_access_token() {
        let env = Env::get_env();
        let token = String::from("pk.abc123");
        let mapbox_access_token = MapboxAccessToken { token };
        let result = MapboxAccessToken::new(&env.mapbox_access_token_test);
        assert_eq!(result, mapbox_access_token);
    }
}
