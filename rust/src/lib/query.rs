#![cfg_attr(rustfmt, rustfmt_skip)]

use sqlx::Row;

use crate::{
    geojson::JsonFeature,
    hash,
    model::User,
    password::HashedPassword,
    repository::Repository,
    response::ResponseError,
};

/// Return vector of JsonFeature structs.
pub async fn get_json_features(repo: &Repository) -> Result<Vec<JsonFeature>, ResponseError> {
    let json_features = sqlx::query_as(&repo.sql)
        .fetch_all(&repo.pool)
        .await?;
    Ok(json_features)
}

/// Get user returning username.
pub async fn get_user(repo: &Repository, user: &User) -> Result<User, ResponseError> {
    let row = sqlx::query(&repo.sql)
        .bind(&user.username)
        .fetch_one(&repo.pool)
        .await?;
    let role = row.get("role");
    let username = row.get("username");
    let user = User::new(&Some(&username), &None, role);
    Ok(user)
}

/// Delete user returning username.
pub async fn delete_user(repo: &Repository, user: &User) -> Result<User, ResponseError> {
    let row = sqlx::query(&repo.sql)
        .bind(&user.username)
        .fetch_one(&repo.pool)
        .await?;
    let username = row.get("username");
    let user = User::new(&Some(&username), &None, "");
    Ok(user)
}

/// Insert user returning username.
pub async fn insert_user(repo: &Repository, user: &User) -> Result<User, ResponseError> {
    let text_password = user.password.as_ref().unwrap();
    let hashed_password = hash::generate_hashed_password(text_password)?;
    let row = sqlx::query(&repo.sql)
        .bind(&user.username)
        .bind(hashed_password.as_str())
        .bind(&user.role)
        .fetch_one(&repo.pool)
        .await?;
    let username = row.get("username");
    let user = User::new(&Some(&username), &None, "");
    Ok(user)
}

/// Return HS256 hashed password.
pub async fn get_password(repo: &Repository, user: &User) -> Result<HashedPassword, ResponseError> {
    let row = sqlx::query(&repo.sql)
        .bind(&user.username)
        .fetch_one(&repo.pool)
        .await?;
    let password = row.get("password");
    let hashed_password = HashedPassword::new(password);
    Ok(hashed_password)
}


/// Update HS256 hashed password returning username.
pub async fn update_password(repo: &Repository, user: &User) -> Result<User, ResponseError> {
    let text_password = user.password.as_ref().unwrap();
    let hashed_password = hash::generate_hashed_password(text_password)?;
    let row = sqlx::query(&repo.sql)
        .bind(&user.username)
        .bind(hashed_password.as_str())
        .fetch_one(&repo.pool)
        .await?;
    let username = row.get("username");
    let user = User::new(&Some(&username), &None, "");
    Ok(user)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        model::Layer,
        password::TextPassword,
        postgres::Postgres,
        repository::QuerySQL,
        // testcontainers::postgres,
    };

    #[tokio::test]
    async fn a_insert_user_ok() {
        let role = "user";
        let username = String::from("foo@bar.com");
        let password = "secretPassword";
        let text_password = TextPassword::new(password);
        let sql = Repository::insert_user_sql();
        // let test_pool = postgres::get_test_pool().await.unwrap();
        // let repo = Repository::new(&test_pool, &sql);
        let repo = Repository::new(Postgres::get_pool(), &sql);
        let mut user = User::new(&Some(&username), &Some(&text_password), role);
        let result = insert_user(&repo, &user).await;
        user = User::new(&Some(&username), &None, "");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user);
    }

    #[tokio::test]
    async fn b_insert_user_err() {
        let role = "user";
        let username = String::from("foo@bar.com");
        let password = "secretPassword";
        let text_password = TextPassword::new(password);
        let sql = Repository::insert_user_sql();
        // let test_pool = postgres::get_test_pool().await.unwrap();
        // let repo = Repository::new(&test_pool, &sql);
        let repo = Repository::new(Postgres::get_pool(), &sql);
        let user = User::new(&Some(&username), &Some(&text_password), role);
        let result = insert_user(&repo, &user).await;
        assert!(matches!(result, Err(ResponseError::Database(_))));
    }

    #[tokio::test]
    async fn c_get_user_ok() {
        let role = "user";
        let username = String::from("foo@bar.com");
        let sql = Repository::get_user_sql();
        // let test_pool = postgres::get_test_pool().await.unwrap();
        // let repo = Repository::new(&test_pool, &sql);
        let repo = Repository::new(Postgres::get_pool(), &sql);
        let mut user = User::new(&Some(&username), &None, "");
        let result = get_user(&repo, &user).await;
        user = User::new(&Some(&username), &None, role);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user);
    }

    #[tokio::test]
    async fn d_get_password_ok() {
        let username = String::from("foo@bar.com");
        let password = "$argon2id$v=19$m=19456,t=2,p=1$bnVMV1RsQVpxTks5c3hNQQ$r4g+fMtNBV5srD2zgiVsTU/8EkWREGgy6epi7Ux6d+c";
        let hashed_password = HashedPassword::new(password);
        let sql = Repository::get_password_sql();
        // let test_pool = postgres::get_test_pool().await.unwrap();
        // let repo = Repository::new(&test_pool, &sql);
        let repo = Repository::new(Postgres::get_pool(), &sql);
        let user = User::new(&Some(&username), &None, "");
        let result = get_password(&repo, &user).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), hashed_password);
    }

    #[tokio::test]
    async fn e_update_password_ok() {
        let username = String::from("foo@bar.com");
        let password = "newSecretPassword";
        let text_password = TextPassword::new(password);
        let sql = Repository::update_password_sql();
        // let test_pool = postgres::get_test_pool().await.unwrap();
        // let repo = Repository::new(&test_pool, &sql);
        let repo = Repository::new(Postgres::get_pool(), &sql);
        let mut user = User::new(&Some(&username), &Some(&text_password), "");
        let result = update_password(&repo, &user).await;
        user = User::new(&Some(&username), &None, "");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user);
    }

    #[tokio::test]
    async fn f_delete_user_ok() {
        let username = String::from("foo@bar.com");
        let sql = Repository::delete_user_sql();
        // let test_pool = postgres::get_test_pool().await.unwrap();
        // let repo = Repository::new(&test_pool, &sql);
        let repo = Repository::new(Postgres::get_pool(), &sql);
        let user = User::new(&Some(&username), &None, "");
        let result = delete_user(&repo, &user).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), user);
    }

    #[tokio::test]
    async fn g_get_json_features_ok() {
        let feature = r#"{"type": "Feature", "geometry": {"type":"Point","coordinates":[-76.011422,44.384362]}, "properties": {"name": "Frontenac Arch Biosphere Office", "description": "19 Reynolds Road, Lansdowne, ON. Open Monday to Friday 8:30am - 4:30pm"}}"#;
        let json_features = vec![JsonFeature::new(feature)];
        let columns = "name,description,geom";
        let table = "office";
        let role = "user";
        let layer = Layer::new(columns, table, role);
        let sql = Repository::get_json_features_sql(&layer);
        // let test_pool = postgres::get_test_pool().await.unwrap();
        // let repo = Repository::new(&test_pool, &sql);
        let repo = Repository::new(Postgres::get_pool(), &sql);
        let result = get_json_features(&repo).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), json_features);
    }
}
