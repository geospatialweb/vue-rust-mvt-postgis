use geojson::FeatureCollection;
use salvo::async_trait;
use sqlx::PgPool;

use crate::{
    auth::Jwt,
    env::Env,
    geojson::JsonFeature,
    model::{Layer, User, UserName},
    password::{HashedPassword, TextPassword},
    query::Query,
    types::{AppResult, AuthResult, GeoJsonResult, HashResult, QueryResult, TestcontainersResult, ValidationResult},
};

/// [`Auth`] trait signature.
pub trait AuthHandler {
    fn create_jwt(username: &str, role: &str) -> AuthResult<Jwt>;
}

/// [`GeoJson`] trait signature.
pub trait GeoJsonHandler {
    fn create_feature_collection(json_features: &[JsonFeature]) -> GeoJsonResult<FeatureCollection>;
}

/// [`HashPassword`] trait signatures.
pub trait HashHandler {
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
    async fn set_pool(env: &'static Env) -> AppResult;
    async fn set_server(env: &'static Env) -> AppResult;
}

/// [`Pool`] trait signature.
pub trait PoolHandler {
    fn get_pool() -> PgPool;
}

/// [`QueryMethod`] trait signatures.
#[async_trait]
pub trait QueryFunction<T> {
    async fn get_json_features(query: &Query<Layer>) -> QueryResult<Vec<JsonFeature>>;
    async fn delete_user(query: &Query<User>) -> QueryResult<UserName>;
    async fn get_user(query: &Query<User>) -> QueryResult<UserName>;
    async fn insert_user(query: &Query<User>) -> QueryResult<UserName>;
    async fn get_password(query: &Query<User>) -> QueryResult<HashedPassword>;
    async fn update_password(query: &Query<User>) -> QueryResult<UserName>;
}

/// [`QueryMethod`] trait signatures.
#[async_trait]
pub trait QueryHandler<T> {
    async fn get_json_features(layer: Layer) -> QueryResult<Vec<JsonFeature>>;
    async fn delete_user(user: User) -> QueryResult<UserName>;
    async fn get_user(user: User) -> QueryResult<UserName>;
    async fn insert_user(user: User) -> QueryResult<UserName>;
    async fn get_password(user: User) -> QueryResult<HashedPassword>;
    async fn update_password(user: User) -> QueryResult<UserName>;
}

/// [`QuerySql`] trait signatures.
pub trait QuerySql {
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
pub trait ValidationHandler {
    fn validate_layer(layer: &Layer) -> ValidationResult;
    fn validate_user(user: &User) -> ValidationResult;
}
