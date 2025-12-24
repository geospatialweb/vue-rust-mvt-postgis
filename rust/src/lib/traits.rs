use geojson::FeatureCollection;
use salvo::{
    Request, async_trait,
    http::StatusCode,
    jwt_auth::{ConstDecoder, JwtAuth},
};
use sqlx::PgPool;

use crate::{
    auth::{Jwt, JwtClaims},
    env::Env,
    geojson::JsonFeature,
    model::{Layer, User},
    password::{HashedPassword, TextPassword},
    payload::Payload,
    query::Query,
    types::{AppResult, HandlerResult, TestcontainersResult},
};

/// [`AuthHandler`] trait signature.
pub trait AuthHandler {
    fn handle_jwt_auth(env: &'static Env) -> JwtAuth<JwtClaims, ConstDecoder>;
}

/// [`EnvVar`] trait signature.
pub trait EnvVar {
    fn get_env() -> &'static Env;
}

/// [`GeoJsonHandler`] trait signature.
pub trait FeatureCollectionHandler {
    fn create_feature_collection(json_features: &[JsonFeature]) -> HandlerResult<FeatureCollection>;
}

/// [`HashHandler`] trait signatures.
pub trait HashHandler {
    fn generate_hashed_password(password: &TextPassword) -> HandlerResult<HashedPassword>;
    fn verify_hashed_password_and_password(
        hashed_password: &HashedPassword,
        password: &TextPassword,
    ) -> HandlerResult<bool>;
}

/// [`Helper`] trait signature.
pub trait Helper {
    fn create_string_vector(target: &str) -> Vec<String>;
}

/// [`JwtHandler`] trait signature.
pub trait JwtHandler {
    fn create_jwt(username: &str, role: &str) -> HandlerResult<Jwt>;
}

/// [`Main`] trait signatures.
#[async_trait]
pub trait Main {
    fn load_dotenv() -> AppResult;
    fn set_env() -> AppResult;
    async fn set_pool() -> AppResult;
    async fn set_server() -> AppResult;
}

/// [`ParseRequestHandler<T>`] trait signatures.
#[async_trait]
pub trait ParseRequestHandler<T> {
    fn parse_layer_request(req: &mut Request) -> HandlerResult<Layer>;
    async fn parse_user_request(req: &mut Request) -> HandlerResult<User>;
}

/// [`PasswordHandler`] trait signature.
pub trait PasswordHandler {
    fn confirm_password(password: &Option<TextPassword>) -> HandlerResult<()>;
}

/// [`PayloadHandler<T>`] trait signature.
pub trait PayloadHandler<T> {
    fn create_payload(data: T, status_code: StatusCode) -> Payload<T>;
}

/// [`PoolHandler`] trait signature.
pub trait PoolHandler {
    fn get_pool() -> PgPool;
}

/// [`QueryFunction<T>`] trait signatures.
#[async_trait]
pub trait QueryFunction<T> {
    async fn delete_user(query: &Query<User>) -> HandlerResult<User>;
    async fn get_json_features(query: &Query<Layer>) -> HandlerResult<Vec<JsonFeature>>;
    async fn get_password(query: &Query<User>) -> HandlerResult<HashedPassword>;
    async fn get_user(query: &Query<User>) -> HandlerResult<User>;
    async fn insert_user(query: &Query<User>) -> HandlerResult<User>;
    async fn update_password(query: &Query<User>) -> HandlerResult<User>;
}

/// [`QueryHandler<T>`] trait signatures.
#[async_trait]
pub trait QueryHandler<T> {
    async fn delete_user(user: User) -> HandlerResult<User>;
    async fn get_json_features(layer: Layer) -> HandlerResult<Vec<JsonFeature>>;
    async fn get_password(user: User) -> HandlerResult<HashedPassword>;
    async fn get_user(user: User) -> HandlerResult<User>;
    async fn insert_user(user: User) -> HandlerResult<User>;
    async fn update_password(user: User) -> HandlerResult<User>;
}

/// [`QuerySql`] trait signatures.
pub trait QuerySql {
    fn delete_user() -> String;
    fn get_json_features(layer: &Layer) -> String;
    fn get_password() -> String;
    fn get_user() -> String;
    fn insert_user() -> String;
    fn update_password() -> String;
}

/// [`Service`] trait signature.
pub trait Service {
    fn create_service(env: &'static Env) -> salvo::Service;
}

/// [`Testcontainer`] trait signature.
#[async_trait]
pub trait Testcontainer {
    async fn get_test_pool() -> TestcontainersResult<PgPool>;
}

/// [`ValidationHandler`] trait signatures.
pub trait ValidationHandler {
    fn validate_layer(layer: &Layer) -> HandlerResult<()>;
    fn validate_user(user: &User) -> HandlerResult<()>;
}
