use crate::error::{AppError, ResponseError, TestcontainerError};

pub type AppResult = Result<(), Box<AppError>>;
pub type AuthResult<T> = Result<T, Box<ResponseError>>;
pub type GeoJsonResult<T> = Result<T, Box<ResponseError>>;
pub type HashResult<T> = Result<T, Box<ResponseError>>;
pub type QueryResult<T> = Result<T, Box<ResponseError>>;
pub type TestcontainerResult<T> = Result<T, Box<TestcontainerError>>;
pub type ValidationResult = Result<(), Box<ResponseError>>;
