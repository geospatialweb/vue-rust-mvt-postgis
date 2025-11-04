use geojson::FeatureCollection;
use salvo::{async_trait, http::StatusCode};
use sqlx::PgPool;

use crate::{
    auth::Jwt,
    geojson::JsonFeature,
    model::{Layer, User},
    password::{HashedPassword, TextPassword},
    repository, response,
    types::{AuthResult, GeoJsonResult, HashResult, QueryResult, TestcontainerResult, ValidationResult},
};

/// Auth trait signature.
pub trait Auth {
    fn create_jwt(username: &str, role: &str) -> AuthResult<Jwt>;
}

/// GeoJson trait signature.
pub trait GeoJson {
    fn create_feature_collection(json_features: &[JsonFeature]) -> GeoJsonResult<FeatureCollection>;
}

/// HashGenerate trait signature.
pub trait HashGenerate {
    fn generate_hashed_password(password: &TextPassword) -> HashResult<HashedPassword>;
}

/// HashVerify trait signature.
pub trait HashVerify {
    fn verify_hashed_password_and_password(
        hashed_password: &HashedPassword,
        password: &TextPassword,
    ) -> HashResult<bool>;
}

/// Payload<T> trait signature.
pub trait Payload<T> {
    fn create_payload(data: T, status_code: StatusCode) -> response::Payload<T>;
}

/// Query trait signatures.
#[async_trait]
pub trait Query {
    async fn get_json_features(layer: &Layer) -> QueryResult<Vec<JsonFeature>>;
    async fn delete_user(user: &User) -> QueryResult<User>;
    async fn get_user(user: &User) -> QueryResult<User>;
    async fn insert_user(user: &User) -> QueryResult<User>;
    async fn get_password(user: &User) -> QueryResult<HashedPassword>;
    async fn update_password(user: &User) -> QueryResult<User>;
}

/// Default repository trait signature.
pub trait Repository {
    fn get_default_repository() -> repository::Repository;
}

/// Sql trait signatures.
pub trait Sql {
    fn get_json_features(layer: &Layer) -> String;
    fn delete_user() -> String;
    fn get_user() -> String;
    fn insert_user() -> String;
    fn get_password() -> String;
    fn update_password() -> String;
}

/// Testcontainer trait signature.
#[async_trait]
pub trait Testcontainer {
    async fn get_test_pool() -> TestcontainerResult<PgPool>;
}

/// Validate trait signatures.
pub trait Validate {
    fn validate_layer(layer: &Layer) -> ValidationResult;
    fn validate_user(user: &User) -> ValidationResult;
}
