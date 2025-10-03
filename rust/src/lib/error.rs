use salvo::{
    Scribe,
    http::{HeaderValue, ParseError, Response, StatusCode, header},
};
use serde_json::json;
use std::num::ParseIntError;
use thiserror::Error;

// App error types.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("dotenv error: {0}")]
    Dotenv(#[from] dotenvy::Error),

    #[error("env error: {0}")]
    Env(#[from] envy::Error),

    #[error("postgres error: {0}")]
    Postgres(#[from] sqlx::Error),

    #[error("server tls error: {0}")]
    Server(#[from] std::io::Error),
}

/// Response error types.
#[derive(Debug, Error)]
pub enum ResponseError {
    #[error("argon2 error: {0}")]
    Argon2(#[from] argon2::Error),

    #[error("geojson error: {0}")]
    GeoJson(#[from] geojson::Error),

    #[error("http request error: {0}")]
    HttpRequest(#[from] ParseError),

    #[error("jwt error: {0}")]
    Jwt(#[from] jsonwebtoken::errors::Error),

    #[error("parse int error: {0}")]
    ParseInt(#[from] ParseIntError),

    #[error("postgres error: {0}")]
    Postgres(#[from] sqlx::Error),

    #[error("jwt forbidden")]
    JwtForbidden,

    #[error("jwt unauthorized")]
    JwtUnauthorized,

    #[error("layer validation error")]
    LayerValidation,

    #[error("role validation error")]
    RoleValidation,

    #[error("user validation error")]
    UserValidation,
}

impl ResponseError {
    /// Set response status code for respective response error type.
    fn as_status_code(&self) -> StatusCode {
        match self {
            Self::Argon2(_) => StatusCode::UNAUTHORIZED,
            Self::GeoJson(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::HttpRequest(_) => StatusCode::BAD_REQUEST,
            Self::Jwt(_) => StatusCode::UNAUTHORIZED,
            Self::ParseInt(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Postgres(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::JwtForbidden => StatusCode::FORBIDDEN,
            Self::JwtUnauthorized => StatusCode::UNAUTHORIZED,
            Self::LayerValidation => StatusCode::BAD_REQUEST,
            Self::RoleValidation => StatusCode::BAD_REQUEST,
            Self::UserValidation => StatusCode::BAD_REQUEST,
        }
    }
}

#[rustfmt::skip]
impl Scribe for ResponseError {
    /// Set response header & status code and write response error message.
    fn render(self, res: &mut Response) {
        res.headers_mut()
           .insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
        res.status_code(self.as_status_code())
           .render(json!(&self.to_string()).to_string());
    }
}
