use garde::Validate;
use serde::{Deserialize, Serialize};
use std::fmt::{Debug, Formatter, Result};

use crate::password::TextPassword;

/// [`Layer`] struct with fields containing query URL params with [`garde`] validation.
#[derive(Deserialize, PartialEq, Validate)]
pub struct Layer {
    #[garde(ascii)]
    pub columns: String,
    #[garde(ascii)]
    pub table: String,
    #[garde(ascii)]
    pub role: String,
}

/// [`User`] struct with fields containing query URL params with [`garde`] validation.
#[derive(Clone, Deserialize, PartialEq, Serialize, Validate)]
pub struct User {
    #[garde(email)]
    pub username: String,
    #[garde(skip)]
    #[serde(skip_serializing)]
    pub password: Option<TextPassword>,
    #[garde(ascii)]
    #[serde(skip_serializing_if = "String::is_empty")]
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
