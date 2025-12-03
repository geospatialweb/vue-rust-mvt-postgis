use garde::Validate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::fmt::{Debug, Formatter, Result};

/// Plain text password string tuple struct containing query URL param with [`garde`] validation.
#[derive(Clone, Deserialize, PartialEq, Serialize, Validate)]
pub struct TextPassword(#[garde(ascii)] pub String);

impl TextPassword {
    /// Return string slice representation of [`TextPassword`].
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

#[rustfmt::skip]
impl Debug for TextPassword {
    /// Implement [`Debug`] to prevent password leakage into logs.
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("TextPassword")
         .field("password", &"<hidden>")
         .finish()
    }
}

/// HS256 hashed password string tuple struct.
#[derive(FromRow, PartialEq)]
pub struct HashedPassword(pub String);

impl HashedPassword {
    /// Return string slice representation of [`HashedPassword`].
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

#[rustfmt::skip]
impl Debug for HashedPassword {
    /// Implement [`Debug`] to prevent password leakage into logs.
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
       f.debug_struct("HashedPassword")
        .field("password", &"<hidden>")
        .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_password_as_str() {
        let password = String::from("secretPassword");
        let text_password = TextPassword(password.to_owned());
        let result = text_password.as_str();
        assert_eq!(result, &password);
    }

    #[test]
    fn hashed_password_as_str() {
        let password = String::from("secretPassword");
        let hashed_password = TextPassword(password.to_owned());
        let result = hashed_password.as_str();
        assert_eq!(result, &password);
    }
}
