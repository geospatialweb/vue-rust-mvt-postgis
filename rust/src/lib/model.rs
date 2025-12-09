use garde::Validate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::fmt::{Debug, Formatter, Result};

use crate::password::TextPassword;

/// [`Layer`] struct with fields containing query URL params with [`garde`] validation.
#[derive(Clone, Deserialize, PartialEq, Validate)]
pub struct Layer {
    #[garde(ascii)]
    pub columns: String,
    #[garde(ascii)]
    pub table: String,
    #[garde(ascii)]
    pub role: String,
}

/// [`User`] struct with fields containing query URL params with [`garde`] validation.
#[derive(Clone, Deserialize, PartialEq, Validate)]
pub struct User {
    #[garde(email)]
    pub username: String,
    #[garde(skip)]
    pub password: Option<TextPassword>,
    #[garde(ascii)]
    pub role: String,
}

#[rustfmt::skip]
impl Debug for User {
    /// Manually implement Debug to prevent password leakage into logs.
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("User")
         .field("password", &"<hidden>")
         .finish()
    }
}

/// [`UserName`] struct with a string username field.
#[derive(Debug, FromRow, PartialEq, Serialize)]
pub struct UserName {
    pub username: String,
}
