use salvo::{
    Depot, Request, async_trait, handler,
    http::StatusCode,
    jwt_auth::{
        JwtAuthDepotExt,
        JwtAuthState::{Authorized, Forbidden, Unauthorized},
    },
};

use crate::{
    auth::Jwt,
    errors::ResponseError,
    geojson::{FeatureCollection, JsonFeature},
    hash::Hash,
    mapbox::MapboxAccessToken,
    model::{Layer, User},
    password::{HashedPassword, TextPassword},
    query,
    repository::Repository,
    response::Payload,
    traits::{Auth, GeoJson, HashPassword, Query, Repo, Validate},
    types::{AuthResult, GeoJsonResult, HandlerResult, HashResult, QueryResult, ValidationResult},
    validation::Validation,
};

/// [`Handler`] unit struct.
pub struct Handler;

impl Auth for Handler {
    /// Create a JWT.
    fn create_jwt(username: &str, role: &str) -> AuthResult<Jwt> {
        let jwt = Jwt::create_jwt(username, role)?;
        Ok(jwt)
    }
}

impl GeoJson for Handler {
    /// Create a feature collection.
    fn create_feature_collection(json_features: &[JsonFeature]) -> GeoJsonResult<geojson::FeatureCollection> {
        let fc = FeatureCollection::create_feature_collection(json_features)?;
        Ok(fc)
    }
}

impl HashPassword for Handler {
    /// Generate a hashed password.
    fn generate_hashed_password(password: &TextPassword) -> HashResult<HashedPassword> {
        let hashed_password = Hash::generate_hashed_password(password)?;
        Ok(hashed_password)
    }

    /// Verify hashed password and password.
    fn verify_hashed_password_and_password(
        hashed_password: &HashedPassword,
        password: &TextPassword,
    ) -> HashResult<bool> {
        let is_verified = Hash::verify_hashed_password_and_password(hashed_password, password)?;
        Ok(is_verified)
    }
}

#[async_trait]
impl Query for Handler {
    /// Query [`get_json_features`].
    async fn get_json_features(layer: &Layer) -> QueryResult<Vec<JsonFeature>> {
        let json_features = query::get_json_features(&Handler::get_repo(), layer).await?;
        Ok(json_features)
    }

    /// Query [`delete_user`].
    async fn delete_user(user: &User) -> QueryResult<User> {
        let user = query::delete_user(&Handler::get_repo(), user).await?;
        Ok(user)
    }

    /// Query [`get_user`].
    async fn get_user(user: &User) -> QueryResult<User> {
        let user = query::get_user(&Handler::get_repo(), user).await?;
        Ok(user)
    }

    /// Query [`insert_user`].
    async fn insert_user(user: &User) -> QueryResult<User> {
        let user = query::insert_user(&Handler::get_repo(), user).await?;
        Ok(user)
    }

    /// Query [`get_password`].
    async fn get_password(user: &User) -> QueryResult<HashedPassword> {
        let hashed_password = query::get_password(&Handler::get_repo(), user).await?;
        Ok(hashed_password)
    }

    /// Query [`update_password`].
    async fn update_password(user: &User) -> QueryResult<User> {
        let user = query::update_password(&Handler::get_repo(), user).await?;
        Ok(user)
    }
}

impl Repo for Handler {
    /// Get default [`Repository`] PgPool pool connection.
    fn get_repo() -> Repository {
        Repository::default()
    }
}

impl Validate for Handler {
    /// Validate layer.
    fn validate_layer(layer: &Layer) -> ValidationResult {
        Validation::validate_layer(layer)?;
        Ok(())
    }

    /// Validate user.
    fn validate_user(user: &User) -> ValidationResult {
        Validation::validate_user(user)?;
        Ok(())
    }
}

/// Return GeoJSON feature collection.
#[handler]
pub async fn handle_get_geojson_feature_collection(
    depot: &mut Depot,
    req: &mut Request,
) -> HandlerResult<geojson::FeatureCollection> {
    match depot.jwt_auth_state() {
        Authorized => {
            let layer = req
                .parse_queries::<Layer>()
                .map_err(|err| Box::new(ResponseError::ParseRequest(err)))?;
            Handler::validate_layer(&layer)?;
            let json_features = Handler::get_json_features(&layer).await?;
            let fc = Handler::create_feature_collection(&json_features)?;
            Ok(Payload::new(fc.into(), StatusCode::OK))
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
    Ok(Payload::new(jwt.into(), StatusCode::OK))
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
            let token = depot.obtain::<MapboxAccessToken>().unwrap().to_owned();
            Ok(Payload::new(token.into(), StatusCode::OK))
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
    Ok(Payload::new(login.into(), StatusCode::OK))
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
    Ok(Payload::new(user.into(), StatusCode::CREATED))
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
            Ok(Payload::new(user.into(), StatusCode::OK))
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
            Ok(Payload::new(user.into(), StatusCode::OK))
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
    Ok(Payload::new(user.into(), StatusCode::OK))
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
            Ok(Payload::new(user.into(), StatusCode::OK))
        }
        Unauthorized => Err(Box::new(ResponseError::JwtUnauthorized)),
        Forbidden => Err(Box::new(ResponseError::JwtForbidden)),
    }
}
