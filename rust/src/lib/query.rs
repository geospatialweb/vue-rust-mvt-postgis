use sqlx::Row;

use crate::{
    error::ResponseError,
    geojson::JsonFeature,
    hash,
    model::{Layer, User},
    password::{HashedPassword, TextPassword},
    repository::Repository,
    traits::{HashGenerate, Sql},
    types::{HashResult, QueryResult},
};

/// [`Query`] string tuple struct.
struct Query(String);

impl Query {
    /// Return string slice representation of [`Query`].
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl HashGenerate for Query {
    /// Generate hashed password.
    fn generate_hashed_password(password: &TextPassword) -> HashResult<HashedPassword> {
        let result = hash::generate_hashed_password(password)?;
        Ok(result)
    }
}

impl Sql for Query {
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

/// Return a vector of [`JsonFeature`] strings.
pub async fn get_json_features(repo: &Repository, layer: &Layer) -> QueryResult<Vec<JsonFeature>> {
    let sql = Query(Query::get_json_features(layer));
    let json_features = sqlx::query_as::<_, JsonFeature>(sql.as_str())
        .fetch_all(&repo.pool)
        .await
        .map_err(|err| Box::new(ResponseError::Database(err)))?;
    Ok(json_features)
}

/// Delete user returning username.
pub async fn delete_user(repo: &Repository, user: &User) -> QueryResult<User> {
    let sql = Query(Query::delete_user());
    let row = sqlx::query(sql.as_str())
        .bind(&user.username)
        .fetch_one(&repo.pool)
        .await
        .map_err(|err| Box::new(ResponseError::Database(err)))?;
    let username = row.get("username");
    Ok(User::new(&Some(&username), &None, ""))
}

/// Get user returning username.
pub async fn get_user(repo: &Repository, user: &User) -> QueryResult<User> {
    let sql = Query(Query::get_user());
    let row = sqlx::query(sql.as_str())
        .bind(&user.username)
        .fetch_one(&repo.pool)
        .await
        .map_err(|err| Box::new(ResponseError::Database(err)))?;
    let role = row.get("role");
    let username = row.get("username");
    Ok(User::new(&Some(&username), &None, role))
}

/// Insert user returning username.
pub async fn insert_user(repo: &Repository, user: &User) -> QueryResult<User> {
    let password = user.password.as_ref().unwrap();
    let hashed_password = Query::generate_hashed_password(password)?;
    let sql = Query(Query::insert_user());
    let row = sqlx::query(sql.as_str())
        .bind(&user.username)
        .bind(hashed_password.as_str())
        .bind(&user.role)
        .fetch_one(&repo.pool)
        .await
        .map_err(|err| Box::new(ResponseError::Database(err)))?;
    let username = row.get("username");
    Ok(User::new(&Some(&username), &None, ""))
}

/// Return HS256 hashed password.
pub async fn get_password(repo: &Repository, user: &User) -> QueryResult<HashedPassword> {
    let sql = Query(Query::get_password());
    let row = sqlx::query(sql.as_str())
        .bind(&user.username)
        .fetch_one(&repo.pool)
        .await
        .map_err(|err| Box::new(ResponseError::Database(err)))?;
    let password = row.get("password");
    Ok(HashedPassword(password))
}

/// Update HS256 hashed password returning username.
pub async fn update_password(repo: &Repository, user: &User) -> QueryResult<User> {
    let password = user.password.as_ref().unwrap();
    let hashed_password = Query::generate_hashed_password(password)?;
    let sql = Query(Query::update_password());
    let row = sqlx::query(sql.as_str())
        .bind(&user.username)
        .bind(hashed_password.as_str())
        .fetch_one(&repo.pool)
        .await
        .map_err(|err| Box::new(ResponseError::Database(err)))?;
    let username = row.get("username");
    Ok(User::new(&Some(&username), &None, ""))
}

#[cfg(test)]
mod tests {
    use salvo::async_trait;
    use sqlx::PgPool;
    use testcontainers_modules::testcontainers::TestcontainersError;

    use super::*;
    use crate::{error::TestcontainerError, testcontainers, traits::Testcontainer, types::TestcontainerResult};

    #[async_trait]
    impl Testcontainer for Query {
        /// Get [`Testcontainers`] test pool.
        async fn get_test_pool() -> TestcontainerResult<PgPool> {
            let pool = testcontainers::get_test_pool()
                .await
                .map_err(|err| Box::new(TestcontainerError::Testcontainers(TestcontainersError::Other(err))))?;
            Ok(pool)
        }
    }

    async fn insert_test_user(repo: &Repository) {
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password = String::from("secretPassword");
        let text_password = TextPassword(password);
        let user = User::new(&Some(&username), &Some(&text_password), &role);
        let _ = insert_user(repo, &user).await;
    }

    #[tokio::test]
    async fn get_json_features_ok() {
        let test_pool = Query::get_test_pool().await.unwrap();
        let repo = Repository::new(&test_pool);
        let feature = String::from(
            r#"{"type": "Feature", "geometry": {"type":"Point","coordinates":[-76.011422,44.384362]}, "properties": {"name": "Frontenac Arch Biosphere Office", "description": "19 Reynolds Road, Lansdowne, ON. Open Monday to Friday 8:30am - 4:30pm"}}"#,
        );
        let json_features = vec![JsonFeature(feature)];
        let columns = String::from("name,description,geom");
        let table = String::from("office");
        let role = String::from("user");
        let layer = Layer::new(&columns, &table, &role);
        let result = get_json_features(&repo, &layer).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), json_features);
    }

    #[tokio::test]
    async fn delete_user_ok() {
        let test_pool = Query::get_test_pool().await.unwrap();
        let repo = Repository::new(&test_pool);
        insert_test_user(&repo).await;
        let username = String::from("foo@bar.com");
        let user = User::new(&Some(&username), &None, "");
        let result = delete_user(&repo, &user).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user);
    }

    #[tokio::test]
    async fn get_user_ok() {
        let test_pool = Query::get_test_pool().await.unwrap();
        let repo = Repository::new(&test_pool);
        insert_test_user(&repo).await;
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let user = User::new(&Some(&username), &None, &role);
        let result = get_user(&repo, &user).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user);
    }

    #[tokio::test]
    async fn insert_user_ok() {
        let test_pool = Query::get_test_pool().await.unwrap();
        let repo = Repository::new(&test_pool);
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password = String::from("secretPassword");
        let text_password = TextPassword(password);
        let mut user = User::new(&Some(&username), &Some(&text_password), &role);
        let result = insert_user(&repo, &user).await;
        user = User::new(&Some(&username), &None, "");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user);
    }

    #[tokio::test]
    async fn get_password_ok() {
        let test_pool = Query::get_test_pool().await.unwrap();
        let repo = Repository::new(&test_pool);
        insert_test_user(&repo).await;
        let username = String::from("foo@bar.com");
        let password = String::from(
            "$argon2id$v=19$m=19456,t=2,p=1$bnVMV1RsQVpxTks5c3hNQQ$r4g+fMtNBV5srD2zgiVsTU/8EkWREGgy6epi7Ux6d+c",
        );
        let hashed_password = HashedPassword(password);
        let user = User::new(&Some(&username), &None, "");
        let result = get_password(&repo, &user).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), hashed_password);
    }

    #[tokio::test]
    async fn update_password_ok() {
        let test_pool = Query::get_test_pool().await.unwrap();
        let repo = Repository::new(&test_pool);
        insert_test_user(&repo).await;
        let username = String::from("foo@bar.com");
        let password = String::from("newSecretPassword");
        let text_password = TextPassword(password);
        let mut user = User::new(&Some(&username), &Some(&text_password), "");
        let result = update_password(&repo, &user).await;
        user = User::new(&Some(&username), &None, "");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user);
    }
}
