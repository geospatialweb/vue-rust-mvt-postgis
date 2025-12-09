use salvo::async_trait;
use sqlx::PgPool;

use crate::{
    errors::ResponseError,
    geojson::JsonFeature,
    handler::Handler,
    model::{Layer, User, UserName},
    password::HashedPassword,
    traits::{HashHandler, QueryFunction, QuerySql},
    types::QueryResult,
};

/// [`Sql`] string tuple struct.
pub struct Sql(pub String);

impl Sql {
    /// Return string slice representation of [`Sql`].
    fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl QuerySql for Sql {
    /// Query [`get_json_features`] SQL statement.
    fn get_json_features(layer: &Layer) -> String {
        format!(
            "SELECT ST_AsGeoJSON(feature.*) AS feature FROM (SELECT {} FROM {}) AS feature",
            &layer.columns, &layer.table
        )
    }

    /// Query [`delete_user`] SQL statement.
    fn delete_user() -> String {
        String::from("DELETE FROM users WHERE username = $1 RETURNING username")
    }

    /// Query [`get_user`] SQL statement.
    fn get_user() -> String {
        String::from("SELECT username, role FROM users WHERE username = $1")
    }

    /// Query [`insert_user`] SQL statement.
    fn insert_user() -> String {
        String::from("INSERT INTO users (username, password, role) VALUES ($1, $2, $3) RETURNING username")
    }

    /// Query [`get_password`] SQL statement.
    fn get_password() -> String {
        String::from("SELECT password FROM users WHERE username = $1")
    }

    /// Query [`update_password`] SQL statement.
    fn update_password() -> String {
        String::from("UPDATE users SET password = $2 WHERE username = $1 RETURNING username")
    }
}

/// [`Query<T>`] struct with data, pool and sql fields.
pub struct Query<T> {
    pub data: T,
    pub pool: PgPool,
    pub sql: Sql,
}

#[async_trait]
impl<T> QueryFunction<T> for Query<T> {
    /// Return a vector of [`JsonFeature`] strings.
    async fn get_json_features(query: &Query<Layer>) -> QueryResult<Vec<JsonFeature>> {
        let json_features = sqlx::query_as::<_, JsonFeature>(query.sql.as_str())
            .fetch_all(&query.pool)
            .await
            .map_err(|err| Box::new(ResponseError::Query(err)))?;
        Ok(json_features)
    }

    /// Delete a user returning username.
    async fn delete_user(query: &Query<User>) -> QueryResult<UserName> {
        let user_name = sqlx::query_as::<_, UserName>(query.sql.as_str())
            .bind(&query.data.username)
            .fetch_one(&query.pool)
            .await
            .map_err(|err| Box::new(ResponseError::Query(err)))?;
        Ok(user_name)
    }

    /// Get a user returning username.
    async fn get_user(query: &Query<User>) -> QueryResult<UserName> {
        let user_name = sqlx::query_as::<_, UserName>(query.sql.as_str())
            .bind(&query.data.username)
            .fetch_one(&query.pool)
            .await
            .map_err(|err| Box::new(ResponseError::Query(err)))?;
        Ok(user_name)
    }

    /// Insert a user returning username.
    async fn insert_user(query: &Query<User>) -> QueryResult<UserName> {
        let password = &query.data.password.clone().unwrap();
        let hashed_password = Handler::generate_hashed_password(password)?;
        let user_name = sqlx::query_as::<_, UserName>(query.sql.as_str())
            .bind(&query.data.username)
            .bind(hashed_password.as_str())
            .bind(&query.data.role)
            .fetch_one(&query.pool)
            .await
            .map_err(|err| Box::new(ResponseError::Query(err)))?;
        Ok(user_name)
    }

    /// Return the HS256 hashed password.
    async fn get_password(query: &Query<User>) -> QueryResult<HashedPassword> {
        let hashed_password = sqlx::query_as::<_, HashedPassword>(query.sql.as_str())
            .bind(&query.data.username)
            .fetch_one(&query.pool)
            .await
            .map_err(|err| Box::new(ResponseError::Query(err)))?;
        Ok(hashed_password)
    }

    /// Update the HS256 hashed password returning username.
    async fn update_password(query: &Query<User>) -> QueryResult<UserName> {
        let password = &query.data.password.clone().unwrap();
        let hashed_password = Handler::generate_hashed_password(password)?;
        let user_name = sqlx::query_as::<_, UserName>(query.sql.as_str())
            .bind(&query.data.username)
            .bind(hashed_password.as_str())
            .fetch_one(&query.pool)
            .await
            .map_err(|err| Box::new(ResponseError::Query(err)))?;
        Ok(user_name)
    }
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;
    use testcontainers_modules::testcontainers::TestcontainersError;

    use super::*;
    use crate::{errors, password::TextPassword, testcontainers, traits::Testcontainers, types::TestcontainersResult};

    struct Query;

    #[rustfmt::skip]
    #[async_trait]
    impl Testcontainers for Query {
        async fn get_test_pool() -> TestcontainersResult<PgPool> {
            let pool = testcontainers::get_test_pool()
                .await
                .map_err(|err| {
                    Box::new(errors::TestcontainersError::Testcontainers(TestcontainersError::Other(err)))
                })?;
            Ok(pool)
        }
    }

    struct QueryLayer {
        pool: PgPool,
        sql: Sql,
    }

    struct QueryUser {
        data: User,
        pool: PgPool,
        sql: Sql,
    }

    async fn get_json_features(query: &QueryLayer) -> QueryResult<Vec<JsonFeature>> {
        let json_features = sqlx::query_as::<_, JsonFeature>(query.sql.as_str())
            .fetch_all(&query.pool)
            .await
            .map_err(|err| Box::new(ResponseError::Query(err)))?;
        Ok(json_features)
    }
    async fn delete_user(query: &QueryUser) -> QueryResult<UserName> {
        let user_name = sqlx::query_as::<_, UserName>(query.sql.as_str())
            .bind(&query.data.username)
            .fetch_one(&query.pool)
            .await
            .map_err(|err| Box::new(ResponseError::Query(err)))?;
        Ok(user_name)
    }

    async fn get_user(query: &QueryUser) -> QueryResult<UserName> {
        let user_name = sqlx::query_as::<_, UserName>(query.sql.as_str())
            .bind(&query.data.username)
            .fetch_one(&query.pool)
            .await
            .map_err(|err| Box::new(ResponseError::Query(err)))?;
        Ok(user_name)
    }

    async fn insert_user(query: &QueryUser) -> QueryResult<UserName> {
        let password = &query.data.password.clone().unwrap();
        let hashed_password = Handler::generate_hashed_password(password)?;
        let user_name = sqlx::query_as::<_, UserName>(query.sql.as_str())
            .bind(&query.data.username)
            .bind(hashed_password.as_str())
            .bind(&query.data.role)
            .fetch_one(&query.pool)
            .await
            .map_err(|err| Box::new(ResponseError::Query(err)))?;
        Ok(user_name)
    }

    async fn get_password(query: &QueryUser) -> QueryResult<HashedPassword> {
        let hashed_password = sqlx::query_as::<_, HashedPassword>(query.sql.as_str())
            .bind(&query.data.username)
            .fetch_one(&query.pool)
            .await
            .map_err(|err| Box::new(ResponseError::Query(err)))?;
        Ok(hashed_password)
    }

    async fn update_password(query: &QueryUser) -> QueryResult<UserName> {
        let password = &query.data.password.clone().unwrap();
        let hashed_password = Handler::generate_hashed_password(password)?;
        let user_name = sqlx::query_as::<_, UserName>(query.sql.as_str())
            .bind(&query.data.username)
            .bind(hashed_password.as_str())
            .fetch_one(&query.pool)
            .await
            .map_err(|err| Box::new(ResponseError::Query(err)))?;
        Ok(user_name)
    }

    #[rustfmt::skip]
    async fn insert_test_user(pool: &PgPool) {
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password = Some(TextPassword(String::from("secretPassword")));
        let data = User { username, password, role };
        let pool = pool.to_owned();
        let sql = Sql(<Sql as QuerySql>::insert_user());
        let query = QueryUser { data, pool, sql };
        let _ = insert_user(&query).await;
    }

    #[rustfmt::skip]
    #[tokio::test]
    async fn get_json_features_ok() {
        let pool = Query::get_test_pool().await.unwrap();
        let feature = String::from(
            r#"{"type": "Feature", "geometry": {"type":"Point","coordinates":[-76.011422,44.384362]}, "properties": {"name": "Frontenac Arch Biosphere Office", "description": "19 Reynolds Road, Lansdowne, ON. Open Monday to Friday 8:30am - 4:30pm"}}"#,
        );
        let columns = String::from("name,description,geom");
        let table = String::from("office");
        let role = String::from("user");
        let layer = Layer { columns, table, role };
        let sql = Sql(<Sql as QuerySql>::get_json_features(&layer));
        let query = QueryLayer { pool, sql };
        let json_features = vec![JsonFeature { feature }];
        let result = get_json_features(&query).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), json_features);
    }

    #[rustfmt::skip]
    #[tokio::test]
    async fn delete_user_ok() {
        let pool = Query::get_test_pool().await.unwrap();
        insert_test_user(&pool).await;
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password: Option<TextPassword> = None;
        let data = User { username, password, role };
        let sql = Sql(<Sql as QuerySql>::delete_user());
        let query = QueryUser { data, pool, sql };
        let username = String::from("foo@bar.com");
        let user_name = UserName { username };
        let result = delete_user(&query).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user_name);
    }

    #[rustfmt::skip]
    #[tokio::test]
    async fn get_user_ok() {
        let pool = Query::get_test_pool().await.unwrap();
        insert_test_user(&pool).await;
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password: Option<TextPassword> = None;
        let data = User { username, password, role };
        let sql = Sql(<Sql as QuerySql>::get_user());
        let query = QueryUser { data, pool, sql };
        let username = String::from("foo@bar.com");
        let user_name = UserName { username };
        let result = get_user(&query).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user_name);
    }

    #[rustfmt::skip]
    #[tokio::test]
    async fn insert_user_ok() {
        let pool = Query::get_test_pool().await.unwrap();
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password = Some(TextPassword(String::from("secretPassword")));
        let data = User { username, password, role };
        let sql = Sql(<Sql as QuerySql>::insert_user());
        let query = QueryUser { data, pool, sql };
        let username = String::from("foo@bar.com");
        let user_name = UserName { username };
        let result = insert_user(&query).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user_name);
    }

    #[rustfmt::skip]
    #[tokio::test]
    async fn get_password_ok() {
        let pool = Query::get_test_pool().await.unwrap();
        insert_test_user(&pool).await;
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password: Option<TextPassword> = None;
        let data = User { username, password, role };
        let sql = Sql(<Sql as QuerySql>::get_password());
        let query = QueryUser { data, pool, sql };
        let hashed_password = HashedPassword(String::from(
            "$argon2id$v=19$m=19456,t=2,p=1$bnVMV1RsQVpxTks5c3hNQQ$r4g+fMtNBV5srD2zgiVsTU/8EkWREGgy6epi7Ux6d+c",
        ));
        let result = get_password(&query).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), hashed_password);
    }

    #[rustfmt::skip]
    #[tokio::test]
    async fn update_password_ok() {
        let pool = Query::get_test_pool().await.unwrap();
        insert_test_user(&pool).await;
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password = Some(TextPassword(String::from("secretPassword")));
        let data = User { username, password, role };
        let sql = Sql(<Sql as QuerySql>::update_password());
        let query = QueryUser { data, pool, sql };
        let username = String::from("foo@bar.com");
        let user_name = UserName { username };
        let result = update_password(&query).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user_name);
    }
}
