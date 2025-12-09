use salvo::{Depot, Request, Response, Scribe, Writer, async_trait, http::StatusCode};
use serde_json::json;
use testcontainers_modules::testcontainers;
use thiserror::Error;

/// App error enum eith error variants.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("")]
    Dotenv(#[from] dotenvy::Error),

    #[error("")]
    Env(#[from] envy::Error),

    #[error("")]
    Pool(#[from] sqlx::Error),

    #[error("")]
    Server(#[from] std::io::Error),
}

/// Response error enum eith error variants.
#[derive(Debug, Error)]
pub enum ResponseError {
    #[error("auth error: {0}")]
    Auth(#[from] jsonwebtoken::errors::Error),

    #[error("geojson error: {0}")]
    GeoJson(#[from] geojson::Error),

    #[error("hash error: {0}")]
    Hash(#[from] argon2::Error),

    #[error("parse int error: {0}")]
    ParseInt(#[from] std::num::ParseIntError),

    #[error("parse http request error: {0}")]
    ParseRequest(#[from] salvo::http::ParseError),

    #[error("password error: {0}")]
    Password(#[from] salvo::Error),

    #[error("query error: {0}")]
    Query(#[from] sqlx::Error),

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
            Self::Auth(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::GeoJson(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Hash(_) => StatusCode::UNAUTHORIZED,
            Self::ParseInt(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::ParseRequest(_) => StatusCode::BAD_REQUEST,
            Self::Password(_) => StatusCode::BAD_REQUEST,
            Self::Query(_) => StatusCode::INTERNAL_SERVER_ERROR,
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

#[async_trait]
impl Writer for Box<ResponseError> {
    /// Write data to [`Response`]. `(#[handler]` macro requires [`Writer`] implementation for [`Box<ResponseError>`]).
    async fn write(self, _req: &mut Request, _depot: &mut Depot, res: &mut Response) {
        self.render(res)
    }
}

/// Testcontainers error enum eith error variants.
#[derive(Debug, Error)]
pub enum TestcontainersError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("parse int error: {0}")]
    ParseInt(#[from] std::num::ParseIntError),

    #[error("database pool error: {0}")]
    Pool(#[from] sqlx::Error),

    #[error("testcontainers error: {0}")]
    Testcontainers(#[from] testcontainers::TestcontainersError),
}
