use chrono::{Duration, Utc};
use jsonwebtoken::{EncodingKey, Header};
use serde::{Deserialize, Serialize};

use crate::{env::Env, error::ResponseError};

/// JWT struct with token and expiry fields.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Jwt {
    jwt_expiry: usize,
    pub jwt_token: String,
}

impl Jwt {
    /// Create new JWT.
    fn new(expiry: usize, token: &str) -> Self {
        Self {
            jwt_expiry: expiry.to_owned(),
            jwt_token: token.to_owned(),
        }
    }
}

/// JWT claims struct with expiry, issuer, role and subject fields.
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct JwtClaims {
    exp: usize,
    iss: String,
    role: String,
    sub: String,
}

impl JwtClaims {
    /// Create new JwtClaims.
    fn new(expiry: usize, issuer: &str, role: &str, subject: &str) -> Self {
        Self {
            exp: expiry.to_owned(),
            iss: issuer.to_owned(),
            role: role.to_owned(),
            sub: subject.to_owned(),
        }
    }
}

/// Return JWT HS256 token and expiry.
pub fn create_jwt(username: &str, role: &str) -> Result<Jwt, ResponseError> {
    let env = Env::get_env();
    let minutes = env.jwt_expiry.parse::<i64>()?;
    let expiry = (Utc::now() + Duration::minutes(minutes)).timestamp() as usize;
    let token = jsonwebtoken::encode(
        &Header::default(),
        &JwtClaims::new(expiry, &env.jwt_issuer, role, username),
        &EncodingKey::from_secret(env.jwt_secret.as_bytes()),
    )?;
    Ok(Jwt::new(expiry, &token))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::postgres::Postgres;

    async fn test_init() {
        dotenvy::dotenv().unwrap();
        Env::set_env().unwrap();
        let env = Env::get_env();
        Postgres::set_pool(&env.postgres_dsn).await.unwrap();
    }

    #[tokio::test]
    async fn create_jwt_ok() {
        test_init().await;
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let result = create_jwt(&username, &role);
        assert!(result.is_ok());
    }

    #[test]
    fn new_jwt() {
        let minutes = 30;
        let expiry = minutes as usize;
        let token = String::from(
            "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJleHAiOjE3Mzg4NzE0NzMsImlzcyI6Imdlb3NwYXRpYWx3ZWIuY2EiLCJyb2xlcyI6InVzZXIiLCJzdWIiOiJmb29AYmFyLmNvbSJ9.9yzeOAb8R8z8woQSi44NXtKS2uZhBQ7qOnAqmg5XYTo",
        );
        let jwt = Jwt {
            jwt_expiry: expiry,
            jwt_token: token.to_owned(),
        };
        let result = Jwt::new(expiry, &token);
        assert_eq!(result, jwt);
    }

    #[test]
    fn new_jwt_claims() {
        let minutes = 30;
        let expiry = (Utc::now() + Duration::minutes(minutes)).timestamp() as usize;
        let issuer = String::from("bar.com");
        let role = String::from("user");
        let subject = String::from("foo@bar.com");
        let jwt_claims = JwtClaims {
            exp: expiry,
            iss: issuer.to_owned(),
            role: role.to_owned(),
            sub: subject.to_owned(),
        };
        let result = JwtClaims::new(expiry, &issuer, &role, &subject);
        assert_eq!(result, jwt_claims);
    }
}
