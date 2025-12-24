use salvo::{
    Router,
    jwt_auth::{ConstDecoder, JwtAuth},
};

use crate::{auth::JwtClaims, env::Env, handler, middleware::Middleware, traits::AuthHandler};

/// [`AppRouter`] unit struct.
pub struct AppRouter;

#[rustfmt::skip]
impl AppRouter {
    /// Create a new [`Router`].
    #[allow(clippy::new_ret_no_self)]
    pub fn new(env: &'static Env) -> Router {
        Router::new()
            .push(
                Router::with_hoop(Self::handle_jwt_auth(env))
                    .push(
                        Router::with_path(&env.admin_path_prefix)
                            .push(Router::with_path(&env.delete_user_endpoint)
                                .delete(handler::handle_delete_user))
                            .push(Router::with_path(&env.get_user_endpoint)
                                .get(handler::handle_get_user))
                            .push(Router::with_path(&env.update_password_endpoint)
                                .patch(handler::handle_update_password)),
                    )
                    .push(
                        Router::with_path(&env.api_path_prefix)
                            .push(Router::with_path(&env.get_geojson_feature_collection_endpoint)
                                .get(handler::handle_get_geojson_feature_collection)),
                    )
            )
            .push(
                Router::with_path(&env.credentials_path_prefix)
                    .push(Router::with_path(&env.get_jwt_endpoint)
                        .get(handler::handle_get_jwt))
                    .push(Router::with_path(&env.register_user_endpoint)
                        .post(handler::handle_register_user))
                    .push(Router::with_path(&env.verify_password_endpoint)
                        .get(handler::handle_verify_password))
                    .push(Router::with_path(&env.verify_username_endpoint)
                        .get(handler::handle_verify_username)),
            )
    }
}

impl AuthHandler for AppRouter {
    /// Create a JWT authentication middleware handler with [`JwtClaims`] validation.
    fn handle_jwt_auth(env: &'static Env) -> JwtAuth<JwtClaims, ConstDecoder> {
        Middleware::handle_jwt_auth(env)
    }
}

#[cfg(test)]
mod tests {
    use salvo::{
        http::{Method, StatusCode},
        test::RequestBuilder,
    };

    use super::*;
    use crate::{auth::Jwt, traits::EnvVar};

    impl EnvVar for AppRouter {
        /// Set a static lifetime [`ENV`].
        fn get_env() -> &'static Env {
            Env::get_env()
        }
    }

    fn create_token() -> String {
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let jwt = Jwt::create_jwt(&username, &role).unwrap();
        jwt.token
    }

    fn get_url(env: &'static Env, prefix: &str, endpoint: &str) -> String {
        format!(
            "http://{}:{}{}{}",
            &env.dev_server_host, &env.server_port, prefix, endpoint
        )
    }

    #[tokio::test]
    async fn a_register_endpoint_err() {
        let env = AppRouter::get_env();
        let body = String::from(r#"{"username":"foo@bar.com", "password":"secretPassword", "role":"user"}"#);
        let url = get_url(env, &env.credentials_path_prefix, &env.register_user_endpoint);
        let res = RequestBuilder::new(url, Method::POST)
            .raw_json(&body)
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn b_register_endpoint_ok() {
        let env = AppRouter::get_env();
        let body = String::from(r#"{"username":"foo@bar.com", "password":"secretPassword", "role":"user"}"#);
        let url = get_url(env, &env.credentials_path_prefix, &env.register_user_endpoint);
        let res = RequestBuilder::new(url, Method::POST)
            .raw_json(&body)
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::CREATED);
    }

    #[tokio::test]
    async fn c_register_endpoint_no_password_err() {
        let env = AppRouter::get_env();
        let body = String::from(r#"{"username":"foo@bar.com", "role":"user"}"#);
        let url = get_url(env, &env.credentials_path_prefix, &env.register_user_endpoint);
        let res = RequestBuilder::new(url, Method::POST)
            .raw_json(&body)
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn d_verify_password_endpoint_ok() {
        let env = AppRouter::get_env();
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password = String::from("secretPassword");
        let url = get_url(env, &env.credentials_path_prefix, &env.verify_password_endpoint);
        let res = RequestBuilder::new(url, Method::GET)
            .queries([("username", &username), ("password", &password), ("role", &role)])
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::OK);
    }

    #[tokio::test]
    async fn e_verify_password_endpoint_err() {
        let env = AppRouter::get_env();
        let role = String::from("user");
        let username = String::from("bar@foo.com");
        let password = String::from("secretPassword");
        let url = get_url(env, &env.credentials_path_prefix, &env.verify_password_endpoint);
        let res = RequestBuilder::new(url, Method::GET)
            .queries([("username", &username), ("password", &password), ("role", &role)])
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn f_verify_password_endpoint_no_password_err() {
        let env = AppRouter::get_env();
        let role = String::from("user");
        let username = String::from("bar@foo.com");
        let url = get_url(env, &env.credentials_path_prefix, &env.verify_password_endpoint);
        let res = RequestBuilder::new(url, Method::GET)
            .queries([("username", &username), ("role", &role)])
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn g_verify_username_endpoint_ok() {
        let env = AppRouter::get_env();
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let url = get_url(env, &env.credentials_path_prefix, &env.verify_username_endpoint);
        let res = RequestBuilder::new(url, Method::GET)
            .queries([("username", &username), ("role", &role)])
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::OK);
    }

    #[tokio::test]
    async fn h_verify_username_endpoint_err() {
        let env = AppRouter::get_env();
        let role = String::from("user");
        let username = String::from("bar@foo.com");
        let url = get_url(env, &env.credentials_path_prefix, &env.verify_username_endpoint);
        let res = RequestBuilder::new(url, Method::GET)
            .queries([("username", &username), ("role", &role)])
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn i_get_jwt_ok() {
        let env = AppRouter::get_env();
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let url = get_url(env, &env.credentials_path_prefix, &env.get_jwt_endpoint);
        let res = RequestBuilder::new(url, Method::GET)
            .queries([("username", &username), ("role", &role)])
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::OK);
    }

    #[tokio::test]
    async fn j_get_jwt_err() {
        let env = AppRouter::get_env();
        let role = String::from("test");
        let username = String::from("foo@bar.com");
        let url = get_url(env, &env.credentials_path_prefix, &env.get_jwt_endpoint);
        let res = RequestBuilder::new(url, Method::GET)
            .queries([("username", &username), ("role", &role)])
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn k_get_user_endpoint_ok() {
        let env = AppRouter::get_env();
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let url = get_url(env, &env.admin_path_prefix, &env.get_user_endpoint);
        let res = RequestBuilder::new(url, Method::GET)
            .bearer_auth(&create_token())
            .queries([("username", &username), ("role", &role)])
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::OK);
    }

    #[tokio::test]
    async fn l_get_user_endpoint_err() {
        let env = AppRouter::get_env();
        let role = String::from("user");
        let username = String::from("bar@foo.com");
        let url = get_url(env, &env.admin_path_prefix, &env.get_user_endpoint);
        let res = RequestBuilder::new(url, Method::GET)
            .bearer_auth(&create_token())
            .queries([("username", &username), ("role", &role)])
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn m_update_password_endpoint_ok() {
        let env = AppRouter::get_env();
        let body = String::from(r#"{"username":"foo@bar.com", "password":"newSecretPassword", "role":"user"}"#);
        let url = get_url(env, &env.admin_path_prefix, &env.update_password_endpoint);
        let res = RequestBuilder::new(url, Method::PATCH)
            .bearer_auth(&create_token())
            .raw_json(&body)
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::OK);
    }

    #[tokio::test]
    async fn n_update_password_endpoint_err() {
        let env = AppRouter::get_env();
        let body = String::from(r#"{"username":"bar@foo.com", "password":"newSecretPassword", "role":"user"}"#);
        let url = get_url(env, &env.admin_path_prefix, &env.update_password_endpoint);
        let res = RequestBuilder::new(url, Method::PATCH)
            .bearer_auth(&create_token())
            .raw_json(&body)
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn o_update_password_endpoint_no_password_err() {
        let env = AppRouter::get_env();
        let body = String::from(r#"{"username":"foo@bar.com", "role":"user"}"#);
        let url = get_url(env, &env.admin_path_prefix, &env.update_password_endpoint);
        let res = RequestBuilder::new(url, Method::PATCH)
            .bearer_auth(&create_token())
            .raw_json(&body)
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn p_delete_user_endpoint_ok() {
        let env = AppRouter::get_env();
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let url = get_url(env, &env.admin_path_prefix, &env.delete_user_endpoint);
        let res = RequestBuilder::new(url, Method::DELETE)
            .bearer_auth(&create_token())
            .queries([("username", &username), ("role", &role)])
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::OK);
    }

    #[tokio::test]
    async fn q_delete_user_endpoint_err() {
        let env = AppRouter::get_env();
        let role = String::from("user");
        let username = String::from("bar@foo.com");
        let url = get_url(env, &env.admin_path_prefix, &env.delete_user_endpoint);
        let res = RequestBuilder::new(url, Method::DELETE)
            .bearer_auth(&create_token())
            .queries([("username", &username), ("role", &role)])
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn r_get_geojson_endpoint_ok() {
        let env = AppRouter::get_env();
        let role = String::from("user");
        let columns = String::from("name,description,geom");
        let table = String::from("office");
        let url = get_url(env, &env.api_path_prefix, &env.get_geojson_feature_collection_endpoint);
        let res = RequestBuilder::new(url, Method::GET)
            .bearer_auth(&create_token())
            .queries([("columns", &columns), ("table", &table), ("role", &role)])
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::OK);
    }

    #[tokio::test]
    async fn s_get_geojson_endpoint_err() {
        let env = AppRouter::get_env();
        let role = String::from("user");
        let columns = String::from("name,description,geom");
        let table = String::from("offices");
        let url = get_url(env, &env.api_path_prefix, &env.get_geojson_feature_collection_endpoint);
        let res = RequestBuilder::new(url, Method::GET)
            .bearer_auth(&create_token())
            .queries([("columns", &columns), ("table", &table), ("role", &role)])
            .send(AppRouter::new(env))
            .await;
        let status_code = res.status_code.unwrap();
        assert_eq!(status_code, StatusCode::BAD_REQUEST);
    }
}
