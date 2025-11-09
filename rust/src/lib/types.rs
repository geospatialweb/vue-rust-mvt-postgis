use crate::{
    errors::{AppError, ResponseError, TestcontainersError},
    response::Payload,
};

pub type AppResult = Result<(), Box<AppError>>;
pub type AuthResult<T> = Result<T, Box<ResponseError>>;
pub type GeoJsonResult<T> = Result<T, Box<ResponseError>>;
pub type HandlerResult<T> = Result<Payload<T>, Box<ResponseError>>;
pub type HashResult<T> = Result<T, Box<ResponseError>>;
pub type QueryResult<T> = Result<T, Box<ResponseError>>;
pub type TestcontainersResult<T> = Result<T, Box<TestcontainersError>>;
pub type ValidationResult = Result<(), Box<ResponseError>>;
