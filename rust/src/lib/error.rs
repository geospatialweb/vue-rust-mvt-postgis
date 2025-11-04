use salvo::{
    Depot, Request, Response, Scribe, Writer, async_trait,
    http::{ParseError, StatusCode},
};
use serde_json::json;
use std::num::ParseIntError;
use testcontainers_modules::testcontainers::TestcontainersError;
use thiserror::Error;

/// App error type eith error variants.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("")]
    Database(#[from] sqlx::Error),

    #[error("")]
    Dotenv(#[from] dotenvy::Error),

    #[error("")]
    Env(#[from] envy::Error),

    #[error("")]
    ServerTls(#[from] std::io::Error),
}

/// Response rror type eith error variants.
#[derive(Debug, Error)]
pub enum ResponseError {
    #[error("argon2 error: {0}")]
    Argon2(#[from] argon2::Error),

    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("geojson error: {0}")]
    GeoJson(#[from] geojson::Error),

    #[error("jwt error: {0}")]
    Jwt(#[from] jsonwebtoken::errors::Error),

    #[error("parse int error: {0}")]
    ParseInt(#[from] ParseIntError),

    #[error("http request parse error: {0}")]
    ParseRequest(#[from] ParseError),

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
    /// Assign response status code to respective response error variant.
    fn as_status_code(&self) -> StatusCode {
        match self {
            Self::Argon2(_) => StatusCode::UNAUTHORIZED,
            Self::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::GeoJson(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Jwt(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::ParseInt(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::ParseRequest(_) => StatusCode::BAD_REQUEST,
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
    /// Set response status code and write response error message.
    fn render(self, res: &mut Response) {
        res.status_code(self.as_status_code())
           .render(json!(&self.to_string()).to_string());
    }
}

/// Write data to [`Response`].
#[async_trait]
impl Writer for Box<ResponseError> {
    async fn write(self, _req: &mut Request, _depot: &mut Depot, res: &mut Response) {
        self.render(res)
    }
}

/// Testcontainer error type eith error variants.
#[derive(Debug, Error)]
pub enum TestcontainerError {
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("parse int error: {0}")]
    ParseInt(#[from] ParseIntError),

    #[error("testcontainers error: {0}")]
    Testcontainers(#[from] TestcontainersError),
}
