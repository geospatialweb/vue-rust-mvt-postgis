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
    model::{Layer, User},
    password::{HashedPassword, TextPassword},
    query::Query,
    repository::Repository,
    response::Payload,
    traits::{Auth, GeoJson, HashPassword, QueryMethod, Repo, Validate},
    types::{AuthResult, GeoJsonResult, HandlerResult, HashResult, QueryResult, ValidationResult},
    validation::Validation,
};

/// [`Handler`] unit struct.
pub struct Handler;

impl Auth for Handler {
    /// Create a [`Jwt`].
    fn create_jwt(username: &str, role: &str) -> AuthResult<Jwt> {
        let jwt = Jwt::create_jwt(username, role)?;
        Ok(jwt)
    }
}

impl GeoJson for Handler {
    /// Create a [`FeatureCollection`].
    fn create_feature_collection(json_features: &[JsonFeature]) -> GeoJsonResult<geojson::FeatureCollection> {
        let fc = FeatureCollection::create_feature_collection(json_features)?;
        Ok(fc)
    }
}

impl HashPassword for Handler {
    /// Generate a [`HashedPassword`].
    fn generate_hashed_password(password: &TextPassword) -> HashResult<HashedPassword> {
        let hashed_password = Hash::generate_hashed_password(password)?;
        Ok(hashed_password)
    }

    /// Verify [`HashedPassword`] and [`TextPassword`].
    fn verify_hashed_password_and_password(
        hashed_password: &HashedPassword,
        password: &TextPassword,
    ) -> HashResult<bool> {
        let is_verified = Hash::verify_hashed_password_and_password(hashed_password, password)?;
        Ok(is_verified)
    }
}

#[async_trait]
impl QueryMethod for Handler {
    /// Query [`get_json_features`].
    async fn get_json_features(repo: &Repository, layer: &Layer) -> QueryResult<Vec<JsonFeature>> {
        let json_features = Query::get_json_features(repo, layer).await?;
        Ok(json_features)
    }

    /// Query [`delete_user`].
    async fn delete_user(repo: &Repository, user: &User) -> QueryResult<User> {
        let user = Query::delete_user(repo, user).await?;
        Ok(user)
    }

    /// Query [`get_user`].
    async fn get_user(repo: &Repository, user: &User) -> QueryResult<User> {
        let user = Query::get_user(repo, user).await?;
        Ok(user)
    }

    /// Query [`insert_user`].
    async fn insert_user(repo: &Repository, user: &User) -> QueryResult<User> {
        let user = Query::insert_user(repo, user).await?;
        Ok(user)
    }

    /// Query [`get_password`].
    async fn get_password(repo: &Repository, user: &User) -> QueryResult<HashedPassword> {
        let hashed_password = Query::get_password(repo, user).await?;
        Ok(hashed_password)
    }

    /// Query [`update_password`].
    async fn update_password(repo: &Repository, user: &User) -> QueryResult<User> {
        let user = Query::update_password(repo, user).await?;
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

/// Return GeoJson [`FeatureCollection`].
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
            let json_features = Handler::get_json_features(&Handler::get_repo(), &layer).await?;
            let fc = Handler::create_feature_collection(&json_features)?;
            Ok(Payload::new(fc.into(), StatusCode::OK))
        }
        Unauthorized => Err(Box::new(ResponseError::JwtUnauthorized)),
        Forbidden => Err(Box::new(ResponseError::JwtForbidden)),
    }
}

/// Return [`Jwt`] with a token and expiry.
#[handler]
pub fn handle_get_auth(req: &mut Request) -> HandlerResult<Jwt> {
    let user = req
        .parse_queries::<User>()
        .map_err(|err| Box::new(ResponseError::ParseRequest(err)))?;
    Handler::validate_user(&user)?;
    let jwt = Handler::create_jwt(&user.username, &user.role)?;
    Ok(Payload::new(jwt.into(), StatusCode::OK))
}

/// Login user. User submitted plain text password is verified against the HS256 hashed password stored in db.
#[handler]
pub async fn handle_login(req: &mut Request) -> HandlerResult<bool> {
    let user = req
        .parse_queries::<User>()
        .map_err(|err| Box::new(ResponseError::ParseRequest(err)))?;
    Handler::validate_user(&user)?;
    let hashed_password = Handler::get_password(&Handler::get_repo(), &user).await?;
    let login = Handler::verify_hashed_password_and_password(
        &hashed_password,
        &user.password.expect("expected a password value"),
    )?;
    Ok(Payload::new(login.into(), StatusCode::OK))
}

/// Register user. User submitted plain text password is converted into a HS256 hash and stored in db.
#[handler]
pub async fn handle_register(req: &mut Request) -> HandlerResult<User> {
    let mut user = req
        .parse_json::<User>()
        .await
        .map_err(|err| Box::new(ResponseError::ParseRequest(err)))?;
    Handler::validate_user(&user)?;
    user = Handler::insert_user(&Handler::get_repo(), &user).await?;
    Ok(Payload::new(user.into(), StatusCode::CREATED))
}

/// Return [`User`].
#[handler]
pub async fn handle_get_user(depot: &mut Depot, req: &mut Request) -> HandlerResult<User> {
    match depot.jwt_auth_state() {
        Authorized => {
            let mut user = req
                .parse_queries::<User>()
                .map_err(|err| Box::new(ResponseError::ParseRequest(err)))?;
            Handler::validate_user(&user)?;
            user = Handler::get_user(&Handler::get_repo(), &user).await?;
            Ok(Payload::new(user.into(), StatusCode::OK))
        }
        Unauthorized => Err(Box::new(ResponseError::JwtUnauthorized)),
        Forbidden => Err(Box::new(ResponseError::JwtForbidden)),
    }
}

/// Delete [`User`] returning username.
#[handler]
pub async fn handle_delete_user(depot: &mut Depot, req: &mut Request) -> HandlerResult<User> {
    match depot.jwt_auth_state() {
        Authorized => {
            let mut user = req
                .parse_queries::<User>()
                .map_err(|err| Box::new(ResponseError::ParseRequest(err)))?;
            Handler::validate_user(&user)?;
            user = Handler::delete_user(&Handler::get_repo(), &user).await?;
            Ok(Payload::new(user.into(), StatusCode::OK))
        }
        Unauthorized => Err(Box::new(ResponseError::JwtUnauthorized)),
        Forbidden => Err(Box::new(ResponseError::JwtForbidden)),
    }
}

/// Validate [`User`] exists in db returning username.
#[handler]
pub async fn handle_validate_user(req: &mut Request) -> HandlerResult<User> {
    let mut user = req
        .parse_queries::<User>()
        .map_err(|err| Box::new(ResponseError::ParseRequest(err)))?;
    Handler::validate_user(&user)?;
    user = Handler::get_user(&Handler::get_repo(), &user).await?;
    Ok(Payload::new(user.into(), StatusCode::OK))
}

/// Update [`User`] password returning username. User submitted plain text password is converted into a HS256 hash and stored in db.
#[handler]
pub async fn handle_update_password(depot: &mut Depot, req: &mut Request) -> HandlerResult<User> {
    match depot.jwt_auth_state() {
        Authorized => {
            let mut user = req
                .parse_json::<User>()
                .await
                .map_err(|err| Box::new(ResponseError::ParseRequest(err)))?;
            Handler::validate_user(&user)?;
            user = Handler::update_password(&Handler::get_repo(), &user).await?;
            Ok(Payload::new(user.into(), StatusCode::OK))
        }
        Unauthorized => Err(Box::new(ResponseError::JwtUnauthorized)),
        Forbidden => Err(Box::new(ResponseError::JwtForbidden)),
    }
}
