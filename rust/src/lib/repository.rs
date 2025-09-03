use sqlx::PgPool;

use crate::model::Layer;

/// Query SQL statements.
pub trait QuerySQL {
    fn get_json_features_sql(layer: &Layer) -> String;
    fn get_user_sql() -> String;
    fn delete_user_sql() -> String;
    fn insert_user_sql() -> String;
    fn get_password_sql() -> String;
    fn update_password_sql() -> String;
}

/// Repository Pattern struct.
pub struct Repository {
    pub pool: PgPool,
    pub sql: String,
}

impl Repository {
    /// Create new Repository.
    pub fn new(pool: &PgPool, sql: &str) -> Self {
        Self {
            pool: pool.to_owned(),
            sql: sql.to_owned(),
        }
    }
}

impl QuerySQL for Repository {
    /// Query `get json features` SQL statement.
    fn get_json_features_sql(layer: &Layer) -> String {
        format!(
            "SELECT ST_AsGeoJSON(feature.*) AS feature FROM (SELECT {} FROM {}) AS feature",
            &layer.columns, &layer.table
        )
    }

    /// Query `get user` SQL statement.
    fn get_user_sql() -> String {
        String::from("SELECT username, role FROM users WHERE username = $1")
    }

    /// Query `delete user` SQL statement.
    fn delete_user_sql() -> String {
        String::from("DELETE FROM users WHERE username = $1 RETURNING username")
    }

    /// Query `insert user` SQL statement.
    fn insert_user_sql() -> String {
        String::from("INSERT INTO users (username, password, role) VALUES ($1, $2, $3) RETURNING username")
    }

    /// Query `get password` SQL statement.
    fn get_password_sql() -> String {
        String::from("SELECT password FROM users WHERE username = $1")
    }

    /// Query `update password` SQL statement.
    fn update_password_sql() -> String {
        String::from("UPDATE users SET password = $2 WHERE username = $1 RETURNING username")
    }
}
