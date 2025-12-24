use salvo::{
    cors::{Cors, CorsHandler},
    http::Method,
    jwt_auth::{ConstDecoder, DecodingKey, HeaderFinder, JwtAuth, Validation},
};

use crate::{auth::JwtClaims, env::Env, helpers::Helpers, traits::Helper};

/// [`Middleware`] unit struct.
pub struct Middleware;

#[rustfmt::skip]
impl Middleware {
    /// Create a new [`Cors`] middleware handler.
    pub fn handle_cors() -> CorsHandler {
        Cors::new()
            .allow_origin(vec![
                "https://www.geospatialweb.ca",
                "http://localhost:4173",
                "http://localhost:5173",
            ])
            .allow_methods(vec![Method::DELETE, Method::GET, Method::PATCH, Method::POST])
            .allow_headers(vec!["Accept", "Authorization", "Content-Type"])
            .into_handler()
    }

    /// Create a JWT authentication middleware handler with [`JwtClaims`] validation.
    pub fn handle_jwt_auth(env: &'static Env) -> JwtAuth<JwtClaims, ConstDecoder> {
        let mut validation = Validation::default();
        let claims = Self::create_string_vector(&env.jwt_claims);
        validation.set_required_spec_claims(&[&claims[0], &claims[1], &claims[2], &claims[3]]);
        let aud = Self::create_string_vector(&env.jwt_audience);
        validation.set_audience(&[&aud[0], &aud[1]]);
        validation.set_issuer(&[&env.jwt_issuer]);
        JwtAuth::new(ConstDecoder::with_validation(
            DecodingKey::from_secret(env.jwt_secret.as_bytes()),
            validation,
        ))
            .finders(vec![Box::new(HeaderFinder::new())])
            .force_passed(true)
    }
}

impl Helper for Middleware {
    fn create_string_vector(target: &str) -> Vec<String> {
        Helpers::create_string_vector(target)
    }
}
