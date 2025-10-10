use geojson::FeatureCollection;
use salvo::{
    Depot, handler,
    http::{Request, StatusCode},
    jwt_auth::{
        JwtAuthDepotExt,
        JwtAuthState::{Authorized, Forbidden, Unauthorized},
    },
};

use crate::{
    auth::{self, Jwt},
    error::ResponseError::{self, JwtForbidden, JwtUnauthorized},
    hash,
    mapbox::MapboxAccessToken,
    model::{Layer, User},
    postgres::Postgres,
    query,
    repository::{QuerySQL, Repository},
    response::Payload,
    validation,
};

type HandlerResult<T> = Result<Payload<T>, ResponseError>;

/// Return GeoJSON feature collection.
#[handler]
pub async fn handle_get_geojson_feature_collection(
    depot: &mut Depot,
    req: &mut Request,
) -> HandlerResult<FeatureCollection> {
    match depot.jwt_auth_state() {
        Authorized => {
            let layer = req.parse_queries::<Layer>()?;
            validation::validate_layer(&layer)?;
            let repo = Repository::new(Postgres::get_pool(), &Repository::get_json_features_sql(&layer));
            let json_features = query::get_json_features(&repo).await?;
            let fc = crate::geojson::create_feature_collection(&json_features)?;
            Ok(Payload::new(fc.into(), StatusCode::OK))
        }
        Unauthorized => Err(JwtUnauthorized),
        Forbidden => Err(JwtForbidden),
    }
}

/// Return JWT.
#[handler]
pub fn handle_get_jwt(req: &mut Request) -> HandlerResult<Jwt> {
    let user = req.parse_queries::<User>()?;
    validation::validate_user(&user)?;
    let jwt = auth::create_jwt(&user.username.unwrap(), &user.role)?;
    Ok(Payload::new(jwt.into(), StatusCode::OK))
}

/// Return Mapbox Access Token.
#[handler]
pub fn handle_get_mapbox_access_token(depot: &mut Depot, req: &mut Request) -> HandlerResult<MapboxAccessToken> {
    match depot.jwt_auth_state() {
        Authorized => {
            let user = req.parse_queries::<User>()?;
            validation::validate_user(&user)?;
            let token = depot.obtain::<MapboxAccessToken>().unwrap().clone();
            Ok(Payload::new(token.into(), StatusCode::OK))
        }
        Unauthorized => Err(JwtUnauthorized),
        Forbidden => Err(JwtForbidden),
    }
}

/// Login user. User submitted plain text password is verified against HS256 hashed password stored in db.
#[handler]
pub async fn handle_login(req: &mut Request) -> HandlerResult<bool> {
    let user = req.parse_queries::<User>()?;
    validation::validate_user(&user)?;
    let repo = Repository::new(Postgres::get_pool(), &Repository::get_password_sql());
    let hashed_password = query::get_password(&repo, &user).await?;
    let login = hash::verify_hashed_password_and_password(&hashed_password, &user.password.unwrap())?;
    Ok(Payload::new(login.into(), StatusCode::OK))
}

/// Register user. User submitted password is converted into HS256 hash and stored in db.
#[handler]
pub async fn handle_register(req: &mut Request) -> HandlerResult<User> {
    let mut user = req.parse_json::<User>().await?;
    validation::validate_user(&user)?;
    let repo = Repository::new(Postgres::get_pool(), &Repository::insert_user_sql());
    user = query::insert_user(&repo, &user).await?;
    Ok(Payload::new(user.into(), StatusCode::CREATED))
}

/// Return user.
#[handler]
pub async fn handle_get_user(depot: &mut Depot, req: &mut Request) -> HandlerResult<User> {
    match depot.jwt_auth_state() {
        Authorized => {
            let mut user = req.parse_queries::<User>()?;
            validation::validate_user(&user)?;
            let repo = Repository::new(Postgres::get_pool(), &Repository::get_user_sql());
            user = query::get_user(&repo, &user).await?;
            Ok(Payload::new(user.into(), StatusCode::OK))
        }
        Unauthorized => Err(JwtUnauthorized),
        Forbidden => Err(JwtForbidden),
    }
}

/// Delete user returning username.
#[handler]
pub async fn handle_delete_user(depot: &mut Depot, req: &mut Request) -> HandlerResult<User> {
    match depot.jwt_auth_state() {
        Authorized => {
            let mut user = req.parse_queries::<User>()?;
            validation::validate_user(&user)?;
            let repo = Repository::new(Postgres::get_pool(), &Repository::delete_user_sql());
            user = query::delete_user(&repo, &user).await?;
            Ok(Payload::new(user.into(), StatusCode::OK))
        }
        Unauthorized => Err(JwtUnauthorized),
        Forbidden => Err(JwtForbidden),
    }
}

/// Validate user exists in db returning username.
#[handler]
pub async fn handle_validate_user(req: &mut Request) -> HandlerResult<User> {
    let mut user = req.parse_queries::<User>()?;
    validation::validate_user(&user)?;
    let repo = Repository::new(Postgres::get_pool(), &Repository::get_user_sql());
    user = query::get_user(&repo, &user).await?;
    Ok(Payload::new(user.into(), StatusCode::OK))
}

/// Update user password returning username. User submitted password is converted into HS256 hash and stored in db.
#[handler]
pub async fn handle_update_password(depot: &mut Depot, req: &mut Request) -> HandlerResult<User> {
    match depot.jwt_auth_state() {
        Authorized => {
            let mut user = req.parse_json::<User>().await?;
            validation::validate_user(&user)?;
            let repo = Repository::new(Postgres::get_pool(), &Repository::update_password_sql());
            user = query::update_password(&repo, &user).await?;
            Ok(Payload::new(user.into(), StatusCode::OK))
        }
        Unauthorized => Err(JwtUnauthorized),
        Forbidden => Err(JwtForbidden),
    }
}
