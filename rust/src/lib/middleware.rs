use salvo::{
    cors::{Cors, CorsHandler},
    http::Method,
    jwt_auth::{ConstDecoder, HeaderFinder, JwtAuth},
};

use crate::{auth::JwtClaims, env::Env};

/// Create new CORS middleware handler.
pub fn handle_cors() -> CorsHandler {
    Cors::new()
        .allow_origin(vec![
            "https://www.geospatialweb.ca",
            "http://localhost:4173",
            "http://localhost:5173",
            "http://localhost:3000",
        ])
        .allow_methods(vec![Method::DELETE, Method::GET, Method::PATCH, Method::POST])
        .allow_headers(vec!["Accept", "Authorization", "Content-Type"])
        .into_handler()
}

/// Create new JWT authentication middleware handler.
pub fn handle_jwt_auth(env: &'static Env) -> JwtAuth<JwtClaims, ConstDecoder> {
    JwtAuth::new(ConstDecoder::from_secret(env.jwt_secret.as_bytes()))
        .finders(vec![Box::new(HeaderFinder::new())])
        .force_passed(true)
}
