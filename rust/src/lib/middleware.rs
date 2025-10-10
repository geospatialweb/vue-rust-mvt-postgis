use salvo::{
    Response,
    cors::{Cors, CorsHandler},
    handler,
    http::{
        Method,
        header::{self, HeaderValue},
    },
    jwt_auth::{ConstDecoder, HeaderFinder, JwtAuth},
};

use crate::auth::JwtClaims;

/// Create new CORS middleware handler.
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

/// Create new JWT authentication middleware handler.
pub fn handle_jwt_auth(secret: &[u8]) -> JwtAuth<JwtClaims, ConstDecoder> {
    JwtAuth::new(ConstDecoder::from_secret(secret))
        .finders(vec![Box::new(HeaderFinder::new())])
        .force_passed(true)
}

/// Set response header handler.
#[handler]
#[rustfmt::skip]
pub fn handle_response_header(res: &mut Response) {
    res.headers_mut()
       .insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
}
