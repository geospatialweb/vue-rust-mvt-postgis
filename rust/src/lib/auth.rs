use chrono::{Duration, Utc};
use jsonwebtoken::{EncodingKey, Header};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::{env::Env, errors::HandlerError, traits::EnvVar, types::HandlerResult};

/// [`Jwt`] struct with expiry and token fields.
#[derive(Serialize)]
pub struct Jwt {
    exp: usize,
    pub token: String,
}

#[rustfmt::skip]
impl Jwt {
    /// Create a [`Jwt`] struct with expiry and token.
    pub fn create_jwt(username: &str, role: &str) -> HandlerResult<Jwt> {
        let env = Self::get_env();
        let minutes = env
            .jwt_expiry
            .parse::<i64>()
            .map_err(|err| Box::new(HandlerError::ParseInt(err)))?;
        let aud = create_jwt_aud_claim(role, 1);
        let exp = (Utc::now() + Duration::minutes(minutes)).timestamp() as usize;
        let iss = env.jwt_issuer.clone();
        let sub = username.to_owned();
        let token = jsonwebtoken::encode(
            &Header::default(),
            &JwtClaims { aud, exp, iss, sub },
            &EncodingKey::from_secret(env.jwt_secret.as_bytes()),
        )
            .map_err(|err| Box::new(HandlerError::Auth(err)))?;
        let jwt = Self { exp, token };
        Ok(jwt)
    }
}

impl EnvVar for Jwt {
    /// Set a static lifetime [`ENV`].
    fn get_env() -> &'static Env {
        Env::get_env()
    }
}

/// Create a JWT [`aud`] claim string HashSet.
fn create_jwt_aud_claim(role: &str, capacity: usize) -> HashSet<String> {
    let mut aud = HashSet::with_capacity(capacity);
    aud.insert(role.to_owned());
    aud
}

/// [`JwtClaims`] struct with audience, expiry, issuer and subject fields.
#[derive(Clone, Deserialize, Serialize)]
pub struct JwtClaims {
    aud: HashSet<String>,
    exp: usize,
    iss: String,
    sub: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_init() {
        dotenvy::dotenv().unwrap();
        Env::set_env().unwrap();
    }

    #[test]
    fn create_jwt_ok() {
        test_init();
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let result = Jwt::create_jwt(&username, &role);
        assert!(result.is_ok());
    }
}
