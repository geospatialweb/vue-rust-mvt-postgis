use crate::error::{AppError, ResponseError};

pub type AppResult = Result<(), AppError>;
pub type AuthResult<T> = Result<T, ResponseError>;
pub type GeoJsonResult<T> = Result<T, ResponseError>;
pub type HashResult<T> = Result<T, ResponseError>;
pub type QueryResult<T> = Result<T, ResponseError>;
pub type ValidationResult = Result<(), ResponseError>;
