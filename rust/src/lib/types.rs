use crate::{
    errors::{AppError, HandlerError, TestcontainersError},
    payload::Payload,
};

pub type AppResult = Result<(), Box<AppError>>;
pub type HandlerResult<T> = Result<T, Box<HandlerError>>;
pub type PayloadResult<T> = Result<Payload<T>, Box<HandlerError>>;
pub type TestcontainersResult<T> = Result<T, Box<TestcontainersError>>;
