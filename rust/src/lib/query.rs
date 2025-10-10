#![cfg_attr(rustfmt, rustfmt_skip)]

use sqlx::Row;

use crate::{
    error::ResponseError,
    geojson::JsonFeature,
    hash,
    model::User,
    password::HashedPassword,
    repository::Repository,
};

type QueryResult<T> = Result<T, ResponseError>;

/// Return vector of JsonFeature structs.
pub async fn get_json_features(repo: &Repository) -> QueryResult<Vec<JsonFeature>> {
    let json_features = sqlx::query_as::<_, JsonFeature>(&repo.sql)
        .fetch_all(&repo.pool)
        .await?;
    Ok(json_features)
}

/// Get user returning username.
pub async fn get_user(repo: &Repository, user: &User) -> QueryResult<User> {
    let row = sqlx::query(&repo.sql)
        .bind(&user.username)
        .fetch_one(&repo.pool)
        .await?;
    let role = row.get("role");
    let username = row.get("username");
    Ok(User::new(&Some(&username), &None, role))
}

/// Delete user returning username.
pub async fn delete_user(repo: &Repository, user: &User) -> QueryResult<User> {
    let row = sqlx::query(&repo.sql)
        .bind(&user.username)
        .fetch_one(&repo.pool)
        .await?;
    let username = row.get("username");
    Ok(User::new(&Some(&username), &None, ""))
}

/// Insert user returning username.
pub async fn insert_user(repo: &Repository, user: &User) -> QueryResult<User> {
    let text_password = user.password.as_ref().unwrap();
    let hashed_password = hash::generate_hashed_password(text_password)?;
    let row = sqlx::query(&repo.sql)
        .bind(&user.username)
        .bind(hashed_password.as_str())
        .bind(&user.role)
        .fetch_one(&repo.pool)
        .await?;
    let username = row.get("username");
    Ok(User::new(&Some(&username), &None, ""))
}

/// Return HS256 hashed password.
pub async fn get_password(repo: &Repository, user: &User) -> QueryResult<HashedPassword> {
    let row = sqlx::query(&repo.sql)
        .bind(&user.username)
        .fetch_one(&repo.pool)
        .await?;
    let password = row.get("password");
    Ok(HashedPassword::new(password))
}


/// Update HS256 hashed password returning username.
pub async fn update_password(repo: &Repository, user: &User) -> QueryResult<User> {
    let text_password = user.password.as_ref().unwrap();
    let hashed_password = hash::generate_hashed_password(text_password)?;
    let row = sqlx::query(&repo.sql)
        .bind(&user.username)
        .bind(hashed_password.as_str())
        .fetch_one(&repo.pool)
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
        repository::QuerySQL,
        testcontainers,
    };

    async fn insert_test_user(test_pool: &PgPool) {
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password = String::from("secretPassword");
        let text_password = TextPassword::new(&password);
        let repo = Repository::new(test_pool, &Repository::insert_user_sql());
        let user = User::new(&Some(&username), &Some(&text_password), &role);
        let _ = insert_user(&repo, &user).await;
    }

    #[tokio::test]
    async fn get_json_features_ok() {
        let test_pool = testcontainers::get_test_pool().await.unwrap();
        let feature = String::from(r#"{"type": "Feature", "geometry": {"type":"Point","coordinates":[-76.011422,44.384362]}, "properties": {"name": "Frontenac Arch Biosphere Office", "description": "19 Reynolds Road, Lansdowne, ON. Open Monday to Friday 8:30am - 4:30pm"}}"#);
        let json_features = vec![JsonFeature::new(&feature)];
        let columns = String::from("name,description,geom");
        let table = String::from("office");
        let role = String::from("user");
        let layer = Layer::new(&columns, &table, &role);
        let repo = Repository::new(&test_pool, &Repository::get_json_features_sql(&layer));
        let result = get_json_features(&repo).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), json_features);
    }

    #[tokio::test]
    async fn get_user_ok() {
        let test_pool = testcontainers::get_test_pool().await.unwrap();
        insert_test_user(&test_pool).await;
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let repo = Repository::new(&test_pool, &Repository::get_user_sql());
        let user = User::new(&Some(&username), &None, &role);
        let result = get_user(&repo, &user).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user);
    }

    #[tokio::test]
    async fn delete_user_ok() {
        let test_pool = testcontainers::get_test_pool().await.unwrap();
        insert_test_user(&test_pool).await;
        let username = String::from("foo@bar.com");
        let repo = Repository::new(&test_pool, &Repository::delete_user_sql());
        let user = User::new(&Some(&username), &None, "");
        let result = delete_user(&repo, &user).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user);
    }

    #[tokio::test]
    async fn insert_user_ok() {
        let test_pool = testcontainers::get_test_pool().await.unwrap();
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password = String::from("secretPassword");
        let text_password = TextPassword::new(&password);
        let repo = Repository::new(&test_pool, &Repository::insert_user_sql());
        let mut user = User::new(&Some(&username), &Some(&text_password), &role);
        let result = insert_user(&repo, &user).await;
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
        let hashed_password = HashedPassword::new(&password);
        let repo = Repository::new(&test_pool, &Repository::get_password_sql());
        let user = User::new(&Some(&username), &None, "");
        let result = get_password(&repo, &user).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), hashed_password);
    }

    #[tokio::test]
    async fn update_password_ok() {
        let test_pool = testcontainers::get_test_pool().await.unwrap();
        insert_test_user(&test_pool).await;
        let username = String::from("foo@bar.com");
        let password = String::from("newSecretPassword");
        let text_password = TextPassword::new(&password);
        let repo = Repository::new(&test_pool, &Repository::update_password_sql());
        let mut user = User::new(&Some(&username), &Some(&text_password), "");
        let result = update_password(&repo, &user).await;
        user = User::new(&Some(&username), &None, "");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user);
    }
}
