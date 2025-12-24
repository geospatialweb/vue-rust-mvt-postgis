use salvo::{
    Depot, Error, Request, async_trait, handler,
    http::{Method, StatusCode},
    jwt_auth::{
        JwtAuthDepotExt,
        JwtAuthState::{Authorized, Forbidden, Unauthorized},
    },
};
use serde::Serialize;
use sqlx::PgPool;

use crate::{
    auth::Jwt,
    errors::HandlerError,
    geojson::{FeatureCollection, JsonFeature},
    hash::Hash,
    model::{Layer, User},
    password::{HashedPassword, TextPassword},
    payload::Payload,
    pool::Pool,
    query::{Query, Sql},
    traits::{
        FeatureCollectionHandler, HashHandler, JwtHandler, ParseRequestHandler, PasswordHandler, PayloadHandler,
        PoolHandler, QueryFunction, QueryHandler, QuerySql, ValidationHandler,
    },
    types::{HandlerResult, PayloadResult},
    validation::Validation,
};

/// [`Handler`] unit struct.
pub struct Handler;

impl FeatureCollectionHandler for Handler {
    /// Create a [`FeatureCollection`].
    fn create_feature_collection(json_features: &[JsonFeature]) -> HandlerResult<geojson::FeatureCollection> {
        let result = FeatureCollection::create_feature_collection(json_features)?;
        Ok(result)
    }
}

impl HashHandler for Handler {
    /// Generate a [`HashedPassword`].
    fn generate_hashed_password(password: &TextPassword) -> HandlerResult<HashedPassword> {
        let result = Hash::generate_hashed_password(password)?;
        Ok(result)
    }

    /// Verify [`HashedPassword`] and [`TextPassword`].
    fn verify_hashed_password_and_password(
        hashed_password: &HashedPassword,
        password: &TextPassword,
    ) -> HandlerResult<bool> {
        let result = Hash::verify_hashed_password_and_password(hashed_password, password)?;
        Ok(result)
    }
}

impl JwtHandler for Handler {
    /// Create a [`Jwt`].
    fn create_jwt(username: &str, role: &str) -> HandlerResult<Jwt> {
        let result = Jwt::create_jwt(username, role)?;
        Ok(result)
    }
}

#[async_trait]
impl<T> ParseRequestHandler<T> for Handler
where
    Query<User>: QueryFunction<T>,
{
    /// Parse layer request data into the [`Layer`] struct.
    fn parse_layer_request(req: &mut Request) -> HandlerResult<Layer> {
        let layer = req
            .parse_queries::<Layer>()
            .map_err(|err| Box::new(HandlerError::ParseRequest(err)))?;
        Ok(layer)
    }

    /// Parse user request data into the [`User`] struct.
    async fn parse_user_request(req: &mut Request) -> HandlerResult<User> {
        if req.method() == Method::PATCH || req.method() == Method::POST {
            let user = req
                .parse_json::<User>()
                .await
                .map_err(|err| Box::new(HandlerError::ParseRequest(err)))?;
            Ok(user)
        } else {
            let user = req
                .parse_queries::<User>()
                .map_err(|err| Box::new(HandlerError::ParseRequest(err)))?;
            Ok(user)
        }
    }
}

impl PasswordHandler for Handler {
    /// [`TextPassword`] is required to be populated with a plain text password submitted by the user.
    fn confirm_password(password: &Option<TextPassword>) -> HandlerResult<()> {
        if password.is_none() {
            let err = String::from("user password is required");
            return Err(Box::new(HandlerError::Password(Error::Other(err.into()))));
        }
        Ok(())
    }
}

impl<T> PayloadHandler<T> for Handler
where
    T: Serialize + Send,
{
    /// Create a new [`Payload<T>`].
    fn create_payload(data: T, status_code: StatusCode) -> Payload<T> {
        Payload::new(data.into(), status_code)
    }
}

impl PoolHandler for Handler {
    /// Get default [`Pool`] PgPool pool connection.
    fn get_pool() -> PgPool {
        Pool::default().pool.clone()
    }
}

#[async_trait]
impl<T> QueryHandler<T> for Handler
where
    Query<User>: QueryFunction<T>,
{
    /// Query [`delete_user`] function.
    async fn delete_user(user: User) -> HandlerResult<User> {
        let sql = Sql(<Sql as QuerySql>::delete_user());
        let query = Query::new(user, Self::get_pool(), sql);
        let result = <Query<T> as QueryFunction<T>>::delete_user(&query).await?;
        Ok(result)
    }

    /// Query [`get_json_features`] function.
    async fn get_json_features(layer: Layer) -> HandlerResult<Vec<JsonFeature>> {
        let sql = Sql(<Sql as QuerySql>::get_json_features(&layer));
        let query = Query::new(layer, Self::get_pool(), sql);
        let result = <Query<T> as QueryFunction<T>>::get_json_features(&query).await?;
        Ok(result)
    }

    /// Query [`get_password`] function.
    async fn get_password(user: User) -> HandlerResult<HashedPassword> {
        let sql = Sql(<Sql as QuerySql>::get_password());
        let query = Query::new(user, Self::get_pool(), sql);
        let result = <Query<T> as QueryFunction<T>>::get_password(&query).await?;
        Ok(result)
    }

    /// Query [`get_user`] function.
    async fn get_user(user: User) -> HandlerResult<User> {
        let sql = Sql(<Sql as QuerySql>::get_user());
        let query = Query::new(user, Self::get_pool(), sql);
        let result = <Query<T> as QueryFunction<T>>::get_user(&query).await?;
        Ok(result)
    }

    /// Query [`insert_user`] function.
    async fn insert_user(user: User) -> HandlerResult<User> {
        let sql = Sql(<Sql as QuerySql>::insert_user());
        let query = Query::new(user, Self::get_pool(), sql);
        let result = <Query<T> as QueryFunction<T>>::insert_user(&query).await?;
        Ok(result)
    }

    /// Query [`update_password`] function.
    async fn update_password(user: User) -> HandlerResult<User> {
        let sql = Sql(<Sql as QuerySql>::update_password());
        let query = Query::new(user, Self::get_pool(), sql);
        let result = <Query<T> as QueryFunction<T>>::update_password(&query).await?;
        Ok(result)
    }
}

impl ValidationHandler for Handler {
    /// Validate layer.
    fn validate_layer(layer: &Layer) -> HandlerResult<()> {
        Validation::validate_layer(layer)?;
        Ok(())
    }

    /// Validate user.
    fn validate_user(user: &User) -> HandlerResult<()> {
        Validation::validate_user(user)?;
        Ok(())
    }
}

/// Delete [`User`] returning boolean.
#[handler]
pub async fn handle_delete_user(depot: &mut Depot, req: &mut Request) -> PayloadResult<User> {
    match depot.jwt_auth_state() {
        Authorized => {
            let user = Handler::parse_user_request(req).await?;
            Handler::validate_user(&user)?;
            let is_deleted = Handler::delete_user(user).await?;
            let result = Handler::create_payload(is_deleted, StatusCode::OK);
            Ok(result)
        }
        Unauthorized => Err(Box::new(HandlerError::JwtUnauthorized)),
        Forbidden => Err(Box::new(HandlerError::JwtForbidden)),
    }
}

/// Create a GeoJSON [`FeatureCollection`].
#[handler]
pub async fn handle_get_geojson_feature_collection(
    depot: &mut Depot,
    req: &mut Request,
) -> PayloadResult<geojson::FeatureCollection> {
    match depot.jwt_auth_state() {
        Authorized => {
            let layer = Handler::parse_layer_request(req)?;
            Handler::validate_layer(&layer)?;
            let json_features = Handler::get_json_features(layer).await?;
            let fc = Handler::create_feature_collection(&json_features)?;
            let result = Handler::create_payload(fc, StatusCode::OK);
            Ok(result)
        }
        Unauthorized => Err(Box::new(HandlerError::JwtUnauthorized)),
        Forbidden => Err(Box::new(HandlerError::JwtForbidden)),
    }
}

/// Create a [`Jwt`] with a token and expiry.
#[handler]
pub async fn handle_get_jwt(req: &mut Request) -> PayloadResult<Jwt> {
    let user = Handler::parse_user_request(req).await?;
    Handler::validate_user(&user)?;
    let jwt = Handler::create_jwt(&user.username, &user.role)?;
    let result = Handler::create_payload(jwt, StatusCode::OK);
    Ok(result)
}

/// Return [`User`].
#[handler]
pub async fn handle_get_user(depot: &mut Depot, req: &mut Request) -> PayloadResult<User> {
    match depot.jwt_auth_state() {
        Authorized => {
            let user = Handler::parse_user_request(req).await?;
            Handler::validate_user(&user)?;
            let user = Handler::get_user(user).await?;
            let result = Handler::create_payload(user, StatusCode::OK);
            Ok(result)
        }
        Unauthorized => Err(Box::new(HandlerError::JwtUnauthorized)),
        Forbidden => Err(Box::new(HandlerError::JwtForbidden)),
    }
}

/// Register user. User submitted plain text password is converted into a HS256 hash and stored in the db.
#[handler]
pub async fn handle_register_user(req: &mut Request) -> PayloadResult<User> {
    let user = Handler::parse_user_request(req).await?;
    Handler::validate_user(&user)?;
    Handler::confirm_password(&user.password)?;
    let user = Handler::insert_user(user).await?;
    let result = Handler::create_payload(user, StatusCode::CREATED);
    Ok(result)
}

/// Update [`User`] password returning boolean. User submitted plain text password is converted into a HS256 hash and stored in the db.
#[handler]
pub async fn handle_update_password(depot: &mut Depot, req: &mut Request) -> PayloadResult<User> {
    match depot.jwt_auth_state() {
        Authorized => {
            let user = Handler::parse_user_request(req).await?;
            Handler::validate_user(&user)?;
            Handler::confirm_password(&user.password)?;
            let is_updated = Handler::update_password(user).await?;
            let result = Handler::create_payload(is_updated, StatusCode::OK);
            Ok(result)
        }
        Unauthorized => Err(Box::new(HandlerError::JwtUnauthorized)),
        Forbidden => Err(Box::new(HandlerError::JwtForbidden)),
    }
}

/// Verify [`TextPassword`] . User submitted plain text password is verified against the HS256 hashed password stored in the db.
#[handler]
pub async fn handle_verify_password(req: &mut Request) -> PayloadResult<bool> {
    let user = Handler::parse_user_request(req).await?;
    Handler::validate_user(&user)?;
    Handler::confirm_password(&user.password)?;
    let hashed_password = Handler::get_password(user.clone()).await?;
    let is_verified = Handler::verify_hashed_password_and_password(&hashed_password, &user.password.unwrap())?;
    let result = Handler::create_payload(is_verified, StatusCode::OK);
    Ok(result)
}

/// Vaerify[`User`] exists in the db returning username.
#[allow(unused_variables)]
#[handler]
pub async fn handle_verify_username(req: &mut Request) -> PayloadResult<User> {
    let user = Handler::parse_user_request(req).await?;
    Handler::validate_user(&user)?;
    let user = Handler::get_user(user).await?;
    let result = Handler::create_payload(user, StatusCode::OK);
    Ok(result)
}
