#![cfg_attr(rustfmt, rustfmt_skip)]

use salvo::{
    Response,
    cors::{Cors, CorsHandler},
    handler,
    http::{
        Method,
        header::{CONTENT_TYPE, HeaderValue},
    },
    jwt_auth::{
        ConstDecoder,
        DecodingKey,
        HeaderFinder,
        JwtAuth,
        Validation,
    },
};

use crate::{auth::JwtClaims, env::Env, helpers};

/// Create new [`Cors`] middleware handler.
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

/// Create JWT authentication middleware handler with [`JwtClaims`] validation.
pub fn handle_jwt_auth(env: &'static Env) -> JwtAuth<JwtClaims, ConstDecoder> {
    let mut validation = Validation::default();
    let claims = helpers::create_string_vector(&env.jwt_claims);
    validation.set_required_spec_claims(&[&claims[0], &claims[1], &claims[2], &claims[3]]);
    let aud = helpers::create_string_vector(&env.jwt_audience);
    validation.set_audience(&[&aud[0], &aud[1]]);
    validation.set_issuer (&[&env.jwt_issuer]);
    JwtAuth::new(ConstDecoder::with_validation(
        DecodingKey::from_secret(env.jwt_secret.as_bytes()),
        validation,
    ))
        .finders(vec![Box::new(HeaderFinder::new())])
        .force_passed(true)
}

/// Set [`Response`] header handler.
#[handler]
pub fn handle_response_header(res: &mut Response) {
    res.headers_mut()
       .insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
}
