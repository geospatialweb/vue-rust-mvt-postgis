#![cfg_attr(rustfmt, rustfmt_skip)]

use geojson::FeatureCollection;
use salvo::{
    Depot, Request, async_trait, handler,
    http::StatusCode,
    jwt_auth::{
        JwtAuthDepotExt,
        JwtAuthState::{Authorized, Forbidden, Unauthorized},
    },
};

use crate::{
    auth::{self, Jwt},
    error::ResponseError,
    geojson::JsonFeature,
    hash,
    mapbox::MapboxAccessToken,
    model::{Layer, User},
    password::{HashedPassword, TextPassword},
    query, repository, response,
    traits::{Auth, GeoJson, HashVerify, Payload, Query, Repository, Validate},
    types::{AuthResult, GeoJsonResult, HashResult, QueryResult, ValidationResult},
    validation,
};

/// [`Handler`] unit struct.
struct Handler;

impl Auth for Handler {
    /// Create jwt.
    fn create_jwt(username: &str, role: &str) -> AuthResult<Jwt> {
        let result = auth::create_jwt(username, role)?;
        Ok(result)
    }
}

impl GeoJson for Handler {
    /// Create features collection.
    fn create_feature_collection(json_features: &[JsonFeature]) -> GeoJsonResult<FeatureCollection> {
        let result = super::geojson::create_feature_collection(json_features)?;
        Ok(result)
    }
}

impl HashVerify for Handler {
    /// Verify hashed password and password.
    fn verify_hashed_password_and_password(
        hashed_password: &HashedPassword,
        password: &TextPassword,
    ) -> HashResult<bool> {
        let result = hash::verify_hashed_password_and_password(hashed_password, password)?;
        Ok(result)
    }
}

impl<T> Payload<T> for Handler {
    /// Create [`Payload<T>`] struct.
    fn create_payload(data: T, status_code: StatusCode) -> response::Payload<T> {
        response::Payload::new(data.into(), status_code)
    }
}

#[async_trait]
impl Query for Handler {
    /// Query [`get_json_features`].
    async fn get_json_features(layer: &Layer) -> QueryResult<Vec<JsonFeature>> {
        let result = query::get_json_features(&Handler::get_default_repository(), layer).await?;
        Ok(result)
    }

    /// Query [`delete_user`].
    async fn delete_user(user: &User) -> QueryResult<User> {
        let result = query::delete_user(&Handler::get_default_repository(), user).await?;
        Ok(result)
    }

    /// Query [`get_user`].
    async fn get_user(user: &User) -> QueryResult<User> {
        let result = query::get_user(&Handler::get_default_repository(), user).await?;
        Ok(result)
    }

    /// Query [`insert_user`].
    async fn insert_user(user: &User) -> QueryResult<User> {
        let result = query::insert_user(&Handler::get_default_repository(), user).await?;
        Ok(result)
    }

    /// Query [`get_password`].
    async fn get_password(user: &User) -> QueryResult<HashedPassword> {
        let result = query::get_password(&Handler::get_default_repository(), user).await?;
        Ok(result)
    }

    /// Query [`update_password`].
    async fn update_password(user: &User) -> QueryResult<User> {
        let result = query::update_password(&Handler::get_default_repository(), user).await?;
        Ok(result)
    }
}

impl Repository for Handler {
    /// Return default repository.
    fn get_default_repository() -> repository::Repository {
        repository::Repository::default()
    }
}

impl Validate for Handler {
    /// Validate layer.
    fn validate_layer(layer: &Layer) -> ValidationResult {
        validation::validate_layer(layer)?;
        Ok(())
    }

    /// Validate user.
    fn validate_user(user: &User) -> ValidationResult {
        validation::validate_user(user)?;
        Ok(())
    }
}

type HandlerResult<T> = Result<response::Payload<T>, Box<ResponseError>>;

/// Return GeoJSON feature collection.
#[handler]
pub async fn handle_get_geojson_feature_collection(
    depot: &mut Depot,
    req: &mut Request,
) -> HandlerResult<FeatureCollection> {
    match depot.jwt_auth_state() {
        Authorized => {
            let layer = req
                .parse_queries::<Layer>()
                .map_err(|err| Box::new(ResponseError::ParseRequest(err)))?;
            Handler::validate_layer(&layer)?;
            let json_features = Handler::get_json_features(&layer).await?;
            let fc = Handler::create_feature_collection(&json_features)?;
            let payload = Handler::create_payload(fc, StatusCode::OK);
            Ok(payload)
        }
        Unauthorized => Err(Box::new(ResponseError::JwtUnauthorized)),
        Forbidden => Err(Box::new(ResponseError::JwtForbidden)),
    }
}

/// Return [`JWT`] with token and expiry.
#[handler]
pub fn handle_get_jwt(req: &mut Request) -> HandlerResult<Jwt> {
    let user = req
        .parse_queries::<User>()
        .map_err(|err| Box::new(ResponseError::ParseRequest(err)))?;
    Handler::validate_user(&user)?;
    let jwt = Handler::create_jwt(&user.username.unwrap(), &user.role)?;
    let payload = Handler::create_payload(jwt, StatusCode::OK);
    Ok(payload)
}

/// Return [`Mapbox Access Token`].
#[handler]
pub fn handle_get_mapbox_access_token(depot: &mut Depot, req: &mut Request) -> HandlerResult<MapboxAccessToken> {
    match depot.jwt_auth_state() {
        Authorized => {
            let user = req
                .parse_queries::<User>()
                .map_err(|err| Box::new(ResponseError::ParseRequest(err)))?;
            Handler::validate_user(&user)?;
            let token = depot.obtain::<MapboxAccessToken>().unwrap().clone();
            let payload = Handler::create_payload(token, StatusCode::OK);
            Ok(payload)
        }
        Unauthorized => Err(Box::new(ResponseError::JwtUnauthorized)),
        Forbidden => Err(Box::new(ResponseError::JwtForbidden)),
    }
}

/// Login user. User submitted plain text password is verified against HS256 hashed password stored in db.
#[handler]
pub async fn handle_login(req: &mut Request) -> HandlerResult<bool> {
    let user = req
        .parse_queries::<User>()
        .map_err(|err| Box::new(ResponseError::ParseRequest(err)))?;
    Handler::validate_user(&user)?;
    let hashed_password = Handler::get_password(&user).await?;
    let login = Handler::verify_hashed_password_and_password(&hashed_password, &user.password.unwrap())?;
    let payload = Handler::create_payload(login, StatusCode::OK);
    Ok(payload)
}

/// Register user. User submitted plain text password is converted into HS256 hash and stored in db.
#[handler]
pub async fn handle_register(req: &mut Request) -> HandlerResult<User> {
    let mut user = req
        .parse_json::<User>()
        .await
        .map_err(|err| Box::new(ResponseError::ParseRequest(err)))?;
    Handler::validate_user(&user)?;
    user = Handler::insert_user(&user).await?;
    let payload = Handler::create_payload(user, StatusCode::CREATED);
    Ok(payload)
}

/// Return user.
#[handler]
pub async fn handle_get_user(depot: &mut Depot, req: &mut Request) -> HandlerResult<User> {
    match depot.jwt_auth_state() {
        Authorized => {
            let mut user = req
                .parse_queries::<User>()
                .map_err(|err| Box::new(ResponseError::ParseRequest(err)))?;
            Handler::validate_user(&user)?;
            user = Handler::get_user(&user).await?;
            let payload = Handler::create_payload(user, StatusCode::OK);
            Ok(payload)
        }
        Unauthorized => Err(Box::new(ResponseError::JwtUnauthorized)),
        Forbidden => Err(Box::new(ResponseError::JwtForbidden)),
    }
}

/// Delete user returning username.
#[handler]
pub async fn handle_delete_user(depot: &mut Depot, req: &mut Request) -> HandlerResult<User> {
    match depot.jwt_auth_state() {
        Authorized => {
            let mut user = req
                .parse_queries::<User>()
                .map_err(|err| Box::new(ResponseError::ParseRequest(err)))?;
            Handler::validate_user(&user)?;
            user = Handler::delete_user(&user).await?;
            let payload = Handler::create_payload(user, StatusCode::OK);
            Ok(payload)
        }
        Unauthorized => Err(Box::new(ResponseError::JwtUnauthorized)),
        Forbidden => Err(Box::new(ResponseError::JwtForbidden)),
    }
}

/// Validate user exists in db returning username.
#[handler]
pub async fn handle_validate_user(req: &mut Request) -> HandlerResult<User> {
    let mut user = req
        .parse_queries::<User>()
        .map_err(|err| Box::new(ResponseError::ParseRequest(err)))?;
    Handler::validate_user(&user)?;
    user = Handler::get_user(&user).await?;
    let payload = Handler::create_payload(user, StatusCode::OK);
    Ok(payload)
}

/// Update user password returning username. User submitted plain text password is converted into a HS256 hash and stored in db.
#[handler]
pub async fn handle_update_password(depot: &mut Depot, req: &mut Request) -> HandlerResult<User> {
    match depot.jwt_auth_state() {
        Authorized => {
            let mut user = req
                .parse_json::<User>()
                .await
                .map_err(|err| Box::new(ResponseError::ParseRequest(err)))?;
            Handler::validate_user(&user)?;
            user = Handler::update_password(&user).await?;
            let payload = Handler::create_payload(user, StatusCode::OK);
            Ok(payload)
        }
        Unauthorized => Err(Box::new(ResponseError::JwtUnauthorized)),
        Forbidden => Err(Box::new(ResponseError::JwtForbidden)),
    }
}
