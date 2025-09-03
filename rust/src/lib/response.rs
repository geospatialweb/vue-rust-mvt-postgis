use salvo::{
    Scribe,
    http::{HeaderValue, ParseError, Response, StatusCode, header},
};
use serde::Serialize;
use serde_json::json;
use thiserror::Error;

/// Response generic types.
#[derive(Serialize)]
#[serde(untagged)]
pub enum ResponseType<T> {
    Type(T),
}

impl<T> From<T> for ResponseType<T> {
    /// Convert source type into response generic type <T>.
    fn from(r#type: T) -> Self {
        ResponseType::Type(r#type)
    }
}

/// Response ResponseType<T> payload data and status code.
pub struct Payload<T> {
    data: ResponseType<T>,
    status_code: StatusCode,
}

impl<T> Payload<T> {
    /// Create new Payload.
    pub fn new(data: ResponseType<T>, status_code: StatusCode) -> Self {
        Self { data, status_code }
    }
}

#[rustfmt::skip]
impl<T: Serialize> Scribe for Payload<T> {
    /// Set response header & status code and write response payload data.
    fn render(self, res: &mut Response) {
        res.headers_mut()
           .insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
        res.status_code(self.status_code)
           .render(json!(&self.data).to_string());
    }
}

/// Response error types.
#[derive(Debug, Error)]
pub enum Error {
    #[error("argon2 error: {0}")]
    Argon2(#[from] argon2::Error),

    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("geojson error: {0}")]
    GeoJson(#[from] geojson::Error),

    #[error("http request error: {0}")]
    HttpRequest(#[from] ParseError),

    #[error("jwt error: {0}")]
    Jwt(#[from] jsonwebtoken::errors::Error),

    #[error("parse int error: {0}")]
    ParseInt(#[from] std::num::ParseIntError),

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

impl Error {
    /// Set response status code for respective response error type.
    fn as_status_code(&self) -> StatusCode {
        match self {
            Self::Argon2(_) => StatusCode::UNAUTHORIZED,
            Self::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::GeoJson(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::HttpRequest(_) => StatusCode::BAD_REQUEST,
            Self::Jwt(_) => StatusCode::UNAUTHORIZED,
            Self::ParseInt(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::JwtForbidden => StatusCode::FORBIDDEN,
            Self::JwtUnauthorized => StatusCode::UNAUTHORIZED,
            Self::LayerValidation => StatusCode::BAD_REQUEST,
            Self::RoleValidation => StatusCode::BAD_REQUEST,
            Self::UserValidation => StatusCode::BAD_REQUEST,
        }
    }
}

#[rustfmt::skip]
impl Scribe for Error {
    /// Set response header & status code and write response error message.
    fn render(self, res: &mut Response) {
        res.headers_mut()
           .insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
        res.status_code(self.as_status_code())
           .render(json!(&self.to_string()).to_string());
    }
}
