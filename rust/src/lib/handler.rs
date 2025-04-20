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
    hash,
    mapbox::MapboxAccessToken,
    model::{Layer, User},
    postgres::Postgres,
    query,
    repository::{QuerySQL, Repository},
    response::{ResponseError, ResponsePayload},
    validation,
};

/// Return GeoJSON feature collection.
#[handler]
pub async fn handle_get_geojson_feature_collection(
    depot: &mut Depot,
    req: &mut Request,
) -> Result<ResponsePayload<FeatureCollection>, ResponseError> {
    match depot.jwt_auth_state() {
        Authorized => {
            let layer = req.parse_queries::<Layer>()?;
            validation::validate_layer(&layer)?;
            let sql = Repository::get_json_features_sql(&layer);
            let repo = Repository::new(Postgres::get_pool(), &sql);
            let json_features = query::get_json_features(&repo).await?;
            let fc = crate::geojson::create_feature_collection(&json_features)?;
            let res = ResponsePayload::new(fc.into(), &StatusCode::OK);
            Ok(res)
        }
        Unauthorized => Err(ResponseError::JwtUnauthorized),
        Forbidden => Err(ResponseError::JwtForbidden),
    }
}

/// Return JWT.
#[handler]
pub async fn handle_get_jwt(req: &mut Request) -> Result<ResponsePayload<Jwt>, ResponseError> {
    let user = req.parse_queries::<User>()?;
    let jwt = auth::create_jwt(&user.username.unwrap(), &user.role)?;
    let res = ResponsePayload::new(jwt.into(), &StatusCode::OK);
    Ok(res)
}

/// Return Mapbox Access Token.
#[handler]
pub fn handle_get_mapbox_access_token(
    depot: &mut Depot,
    req: &mut Request,
) -> Result<ResponsePayload<MapboxAccessToken>, ResponseError> {
    match depot.jwt_auth_state() {
        Authorized => {
            let user = req.parse_queries::<User>()?;
            validation::validate_user(&user)?;
            let token = depot.obtain::<MapboxAccessToken>().unwrap().to_owned();
            let res = ResponsePayload::new(token.into(), &StatusCode::OK);
            Ok(res)
        }
        Unauthorized => Err(ResponseError::JwtUnauthorized),
        Forbidden => Err(ResponseError::JwtForbidden),
    }
}

/// Login user. User submitted plain text password is verified against HS256 hashed password stored in db.
#[handler]
pub async fn handle_login(req: &mut Request) -> Result<ResponsePayload<bool>, ResponseError> {
    let user = req.parse_queries::<User>()?;
    validation::validate_user(&user)?;
    let sql = Repository::get_password_sql();
    let repo = Repository::new(Postgres::get_pool(), &sql);
    let hashed_password = query::get_password(&repo, &user).await?;
    let login = hash::verify_hashed_password_and_password(&hashed_password, &user.password.unwrap())?;
    let res = ResponsePayload::new(login.into(), &StatusCode::OK);
    Ok(res)
}

/// Register user. User submitted password is converted into HS256 hash and stored in db.
#[handler]
pub async fn handle_register(req: &mut Request) -> Result<ResponsePayload<User>, ResponseError> {
    let mut user = req.parse_json::<User>().await?;
    validation::validate_user(&user)?;
    let sql = Repository::insert_user_sql();
    let repo = Repository::new(Postgres::get_pool(), &sql);
    user = query::insert_user(&repo, &user).await?;
    let res = ResponsePayload::new(user.into(), &StatusCode::CREATED);
    Ok(res)
}

/// Return user.
#[handler]
pub async fn handle_get_user(depot: &mut Depot, req: &mut Request) -> Result<ResponsePayload<User>, ResponseError> {
    match depot.jwt_auth_state() {
        Authorized => {
            let mut user = req.parse_queries::<User>()?;
            validation::validate_user(&user)?;
            let sql = Repository::get_user_sql();
            let repo = Repository::new(Postgres::get_pool(), &sql);
            user = query::get_user(&repo, &user).await?;
            let res = ResponsePayload::new(user.into(), &StatusCode::OK);
            Ok(res)
        }
        Unauthorized => Err(ResponseError::JwtUnauthorized),
        Forbidden => Err(ResponseError::JwtForbidden),
    }
}

/// Delete user returning username.
#[handler]
pub async fn handle_delete_user(depot: &mut Depot, req: &mut Request) -> Result<ResponsePayload<User>, ResponseError> {
    match depot.jwt_auth_state() {
        Authorized => {
            let mut user = req.parse_queries::<User>()?;
            validation::validate_user(&user)?;
            let sql = Repository::delete_user_sql();
            let repo = Repository::new(Postgres::get_pool(), &sql);
            user = query::delete_user(&repo, &user).await?;
            let res = ResponsePayload::new(user.into(), &StatusCode::OK);
            Ok(res)
        }
        Unauthorized => Err(ResponseError::JwtUnauthorized),
        Forbidden => Err(ResponseError::JwtForbidden),
    }
}

/// Validate user exists in db returning username.
#[handler]
pub async fn handle_validate_user(req: &mut Request) -> Result<ResponsePayload<User>, ResponseError> {
    let mut user = req.parse_queries::<User>()?;
    validation::validate_user(&user)?;
    let sql = Repository::get_user_sql();
    let repo = Repository::new(Postgres::get_pool(), &sql);
    user = query::get_user(&repo, &user).await?;
    let res = ResponsePayload::new(user.into(), &StatusCode::OK);
    Ok(res)
}

/// Update user password returning username. User submitted password is converted into HS256 hash and stored in db.
#[handler]
pub async fn handle_update_password(
    depot: &mut Depot,
    req: &mut Request,
) -> Result<ResponsePayload<User>, ResponseError> {
    match depot.jwt_auth_state() {
        Authorized => {
            let mut user = req.parse_json::<User>().await?;
            validation::validate_user(&user)?;
            let sql = Repository::update_password_sql();
            let repo = Repository::new(Postgres::get_pool(), &sql);
            user = query::update_password(&repo, &user).await?;
            let res = ResponsePayload::new(user.into(), &StatusCode::OK);
            Ok(res)
        }
        Unauthorized => Err(ResponseError::JwtUnauthorized),
        Forbidden => Err(ResponseError::JwtForbidden),
    }
}
