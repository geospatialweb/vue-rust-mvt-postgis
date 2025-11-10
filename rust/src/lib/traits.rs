use geojson::FeatureCollection;
use salvo::{Service, async_trait};
use sqlx::PgPool;

use crate::{
    auth::Jwt,
    env::Env,
    geojson::JsonFeature,
    model::{Layer, User},
    password::{HashedPassword, TextPassword},
    repository,
    types::{AppResult, AuthResult, GeoJsonResult, HashResult, QueryResult, TestcontainersResult, ValidationResult},
};

/// [`Auth`] trait signature.
pub trait Auth {
    fn create_jwt(username: &str, role: &str) -> AuthResult<Jwt>;
}

/// [`GeoJson`] trait signature.
pub trait GeoJson {
    fn create_feature_collection(json_features: &[JsonFeature]) -> GeoJsonResult<FeatureCollection>;
}

/// [`Hash`] trait signatures.
pub trait Hash {
    fn generate_hashed_password(password: &TextPassword) -> HashResult<HashedPassword>;
    fn verify_hashed_password_and_password(
        hashed_password: &HashedPassword,
        password: &TextPassword,
    ) -> HashResult<bool>;
}

/// [`Main`] trait signatures.
#[async_trait]
pub trait Main {
    fn load_dotenv() -> AppResult;
    fn set_env() -> AppResult;
    async fn set_pool() -> AppResult;
    async fn set_server() -> AppResult;
}

/// [`Query`] trait signatures.
#[async_trait]
pub trait Query {
    async fn get_json_features(layer: &Layer) -> QueryResult<Vec<JsonFeature>>;
    async fn delete_user(user: &User) -> QueryResult<User>;
    async fn get_user(user: &User) -> QueryResult<User>;
    async fn insert_user(user: &User) -> QueryResult<User>;
    async fn get_password(user: &User) -> QueryResult<HashedPassword>;
    async fn update_password(user: &User) -> QueryResult<User>;
}

/// [`Repository`] trait signature.
pub trait Repository {
    fn get_default_repository() -> repository::Repository;
}

/// [`Request`] trait signature.
pub trait Request {
   fn create_request_service(env: &'static Env) -> Service;
}

/// [`Sql`] trait signatures.
pub trait Sql {
    fn get_json_features(layer: &Layer) -> String;
    fn delete_user() -> String;
    fn get_user() -> String;
    fn insert_user() -> String;
    fn get_password() -> String;
    fn update_password() -> String;
}

/// [`Testcontainers`] trait signature.
#[async_trait]
pub trait Testcontainers {
    async fn get_test_pool() -> TestcontainersResult<PgPool>;
}

/// [`Validate`] trait signatures.
pub trait Validate {
    fn validate_layer(layer: &Layer) -> ValidationResult;
    fn validate_user(user: &User) -> ValidationResult;
}
