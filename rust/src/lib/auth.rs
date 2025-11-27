use chrono::{Duration, Utc};
use jsonwebtoken::{EncodingKey, Header};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::{env::Env, errors::ResponseError, types::AuthResult};

/// [`Jwt`] struct with expiry and token fields.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Jwt {
    jwt_expiry: usize,
    pub jwt_token: String,
}

impl Jwt {
    /// Create a new [`Jwt`].
    fn new(expiry: &usize, token: &str) -> Self {
        Self {
            jwt_expiry: expiry.to_owned(),
            jwt_token: token.to_owned(),
        }
    }

    /// Return a [`Jwt`] struct with the token and expiry.
    pub fn create_jwt(username: &str, role: &str) -> AuthResult<Jwt> {
        let env = Env::get_env();
        let minutes = env
            .jwt_expiry
            .parse::<i64>()
            .map_err(|err| Box::new(ResponseError::ParseInt(err)))?;
        let expiry = (Utc::now() + Duration::minutes(minutes)).timestamp() as usize;
        let audience = create_jwt_aud_claim(role, 1);
        let token = jsonwebtoken::encode(
            &Header::default(),
            &JwtClaims::new(&audience, &expiry, &env.jwt_issuer, username),
            &EncodingKey::from_secret(env.jwt_secret.as_bytes()),
        )
        .map_err(|err| Box::new(ResponseError::Auth(err)))?;
        Ok(Self::new(&expiry, &token))
    }
}

/// Create a JWT [`aud`] claim HashSet.
fn create_jwt_aud_claim(role: &str, capacity: usize) -> HashSet<String> {
    let mut aud = HashSet::with_capacity(capacity);
    aud.insert(role.to_string());
    aud
}

/// [`JwtClaims`] struct contianing audience, expiry, issuer and subject fields.
#[derive(Debug, Clone, Deserialize, PartialEq, Serialize)]
pub struct JwtClaims {
    aud: HashSet<String>,
    exp: usize,
    iss: String,
    sub: String,
}

impl JwtClaims {
    /// Create a new [`JwtClaims`].
    fn new(audience: &HashSet<String>, expiry: &usize, issuer: &str, subject: &str) -> Self {
        Self {
            aud: audience.to_owned(),
            exp: expiry.to_owned(),
            iss: issuer.to_owned(),
            sub: subject.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pool::Pool;

    async fn test_init() {
        dotenvy::dotenv().unwrap();
        Env::set_env().unwrap();
        let env = Env::get_env();
        Pool::set_pool(&env.postgres_dsn).await.unwrap();
    }

    #[tokio::test]
    async fn create_jwt_ok() {
        test_init().await;
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let result = Jwt::create_jwt(&username, &role);
        assert!(result.is_ok());
    }

    #[test]
    fn new_jwt() {
        let minutes = 30;
        let expiry = (Utc::now() + Duration::minutes(minutes)).timestamp() as usize;
        let token = String::from(
            "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJleHAiOjE3Mzg4NzE0NzMsImlzcyI6Imdlb3NwYXRpYWx3ZWIuY2EiLCJyb2xlcyI6InVzZXIiLCJzdWIiOiJmb29AYmFyLmNvbSJ9.9yzeOAb8R8z8woQSi44NXtKS2uZhBQ7qOnAqmg5XYTo",
        );
        let jwt = Jwt {
            jwt_expiry: expiry,
            jwt_token: token.to_owned(),
        };
        let result = Jwt::new(&expiry, &token);
        assert_eq!(result, jwt);
    }

    #[test]
    fn new_jwt_claims() {
        let minutes = 30;
        let role = String::from("user");
        let audience = create_jwt_aud_claim(&role, 1);
        let expiry = (Utc::now() + Duration::minutes(minutes)).timestamp() as usize;
        let issuer = String::from("bar.com");
        let subject = String::from("foo@bar.com");
        let jwt_claims = JwtClaims {
            aud: audience.to_owned(),
            exp: expiry,
            iss: issuer.to_owned(),
            sub: subject.to_owned(),
        };
        let result = JwtClaims::new(&audience, &expiry, &issuer, &subject);
        assert_eq!(result, jwt_claims);
    }
}
