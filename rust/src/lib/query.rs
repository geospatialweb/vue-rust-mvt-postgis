#![cfg_attr(rustfmt, rustfmt_skip)]

use sqlx::{PgPool, Row};

use crate::{
    error::ResponseError,
    geojson::JsonFeature,
    hash,
    model::{Layer, User},
    password::HashedPassword,
};

/// Query SQL statements.
trait Sql {
    fn get_json_features(layer: &Layer) -> String;
    fn get_user() -> String;
    fn delete_user() -> String;
    fn insert_user() -> String;
    fn get_password() -> String;
    fn update_password() -> String;
}

struct Query(String);

impl Query {
    /// Return string slice representation of Query.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl Sql for Query {
    /// Query `get json features` SQL statement.
    fn get_json_features(layer: &Layer) -> String {
        format!(
            "SELECT ST_AsGeoJSON(feature.*) AS feature FROM (SELECT {} FROM {}) AS feature",
            layer.columns, layer.table
        )
    }

    /// Query `get user` SQL statement.
    fn get_user() -> String {
        String::from("SELECT username, role FROM users WHERE username = $1")
    }

    /// Query `delete user` SQL statement.
    fn delete_user() -> String {
        String::from("DELETE FROM users WHERE username = $1 RETURNING username")
    }

    /// Query `insert user` SQL statement.
    fn insert_user() -> String {
        String::from("INSERT INTO users (username, password, role) VALUES ($1, $2, $3) RETURNING username")
    }

    /// Query `get password` SQL statement.
    fn get_password() -> String {
        String::from("SELECT password FROM users WHERE username = $1")
    }

    /// Query `update password` SQL statement.
    fn update_password() -> String {
        String::from("UPDATE users SET password = $2 WHERE username = $1 RETURNING username")
    }
}

type QueryResult<T> = Result<T, ResponseError>;

/// Return vector of JsonFeature structs.
pub async fn get_json_features(pool: &PgPool, layer: &Layer) -> QueryResult<Vec<JsonFeature>> {
    let sql = Query(Query::get_json_features(layer));
    let json_features = sqlx::query_as::<_, JsonFeature>(sql.as_str())
        .fetch_all(pool)
        .await?;
    Ok(json_features)
}

/// Get user returning username.
pub async fn get_user(pool: &PgPool, user: &User) -> QueryResult<User> {
    let sql = Query(Query::get_user());
    let row = sqlx::query(sql.as_str())
        .bind(&user.username)
        .fetch_one(pool)
        .await?;
    let role = row.get("role");
    let username = row.get("username");
    Ok(User::new(&Some(&username), &None, role))
}

/// Delete user returning username.
pub async fn delete_user(pool: &PgPool, user: &User) -> QueryResult<User> {
    let sql = Query(Query::delete_user());
    let row = sqlx::query(sql.as_str())
        .bind(&user.username)
        .fetch_one(pool)
        .await?;
    let username = row.get("username");
    Ok(User::new(&Some(&username), &None, ""))
}

/// Insert user returning username.
pub async fn insert_user(pool: &PgPool, user: &User) -> QueryResult<User> {
    let text_password = user.password.as_ref().unwrap();
    let hashed_password = hash::generate_hashed_password(text_password)?;
    let sql = Query(Query::insert_user());
    let row = sqlx::query(sql.as_str())
        .bind(&user.username)
        .bind(hashed_password.as_str())
        .bind(&user.role)
        .fetch_one(pool)
        .await?;
    let username = row.get("username");
    Ok(User::new(&Some(&username), &None, ""))
}

/// Return HS256 hashed password.
pub async fn get_password(pool: &PgPool, user: &User) -> QueryResult<HashedPassword> {
    let sql = Query(Query::get_password());
    let row = sqlx::query(sql.as_str())
        .bind(&user.username)
        .fetch_one(pool)
        .await?;
    let password = row.get("password");
    Ok(HashedPassword(password))
}


/// Update HS256 hashed password returning username.
pub async fn update_password(pool: &PgPool, user: &User) -> QueryResult<User> {
    let text_password = user.password.as_ref().unwrap();
    let hashed_password = hash::generate_hashed_password(text_password)?;
    let sql = Query(Query::update_password());
    let row = sqlx::query(sql.as_str())
        .bind(&user.username)
        .bind(hashed_password.as_str())
        .fetch_one(pool)
        .await?;
    let username = row.get("username");
    Ok(User::new(&Some(&username), &None, ""))
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;

    use super::*;
    use crate::{
        model::Layer,
        password::TextPassword,
        testcontainers,
    };

    async fn insert_test_user(test_pool: &PgPool) {
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password = String::from("secretPassword");
        let text_password = TextPassword(password);
        let user = User::new(&Some(&username), &Some(&text_password), &role);
        let _ = insert_user(test_pool, &user).await;
    }

    #[tokio::test]
    async fn get_json_features_ok() {
        let test_pool = testcontainers::get_test_pool().await.unwrap();
        let feature = String::from(r#"{"type": "Feature", "geometry": {"type":"Point","coordinates":[-76.011422,44.384362]}, "properties": {"name": "Frontenac Arch Biosphere Office", "description": "19 Reynolds Road, Lansdowne, ON. Open Monday to Friday 8:30am - 4:30pm"}}"#);
        let json_features = vec![JsonFeature(feature)];
        let columns = String::from("name,description,geom");
        let table = String::from("office");
        let role = String::from("user");
        let layer = Layer::new(&columns, &table, &role);
        let result = get_json_features(&test_pool, &layer).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), json_features);
    }

    #[tokio::test]
    async fn get_user_ok() {
        let test_pool = testcontainers::get_test_pool().await.unwrap();
        insert_test_user(&test_pool).await;
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let user = User::new(&Some(&username), &None, &role);
        let result = get_user(&test_pool, &user).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user);
    }

    #[tokio::test]
    async fn delete_user_ok() {
        let test_pool = testcontainers::get_test_pool().await.unwrap();
        insert_test_user(&test_pool).await;
        let username = String::from("foo@bar.com");
        let user = User::new(&Some(&username), &None, "");
        let result = delete_user(&test_pool, &user).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user);
    }

    #[tokio::test]
    async fn insert_user_ok() {
        let test_pool = testcontainers::get_test_pool().await.unwrap();
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password = String::from("secretPassword");
        let text_password = TextPassword(password);
        let mut user = User::new(&Some(&username), &Some(&text_password), &role);
        let result = insert_user(&test_pool, &user).await;
        user = User::new(&Some(&username), &None, "");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user);
    }

    #[tokio::test]
    async fn get_password_ok() {
        let test_pool = testcontainers::get_test_pool().await.unwrap();
        insert_test_user(&test_pool).await;
        let username = String::from("foo@bar.com");
        let password = String::from("$argon2id$v=19$m=19456,t=2,p=1$bnVMV1RsQVpxTks5c3hNQQ$r4g+fMtNBV5srD2zgiVsTU/8EkWREGgy6epi7Ux6d+c");
        let hashed_password = HashedPassword(password);
        let user = User::new(&Some(&username), &None, "");
        let result = get_password(&test_pool, &user).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), hashed_password);
    }

    #[tokio::test]
    async fn update_password_ok() {
        let test_pool = testcontainers::get_test_pool().await.unwrap();
        insert_test_user(&test_pool).await;
        let username = String::from("foo@bar.com");
        let password = String::from("newSecretPassword");
        let text_password = TextPassword(password);
        let mut user = User::new(&Some(&username), &Some(&text_password), "");
        let result = update_password(&test_pool, &user).await;
        user = User::new(&Some(&username), &None, "");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user);
    }
}
