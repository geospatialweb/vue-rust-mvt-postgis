use argon2::{Config, Error};

use crate::{
    env::Env,
    errors::HandlerError,
    password::{HashedPassword, TextPassword},
    traits::EnvVar,
    types::HandlerResult,
};

/// [`Hash`] unit struct.
pub struct Hash;

#[rustfmt::skip]
impl Hash {
    /// Generate HS256 hashed password from [`TextPassword`] plain text.
    pub fn generate_hashed_password(password: &TextPassword) -> HandlerResult<HashedPassword> {
        let env = Self::get_env();
        let hash = argon2::hash_encoded(
            password.as_str().as_bytes(),
            env.hash_salt.as_bytes(),
            &Config::default(),
        )
            .map_err(|err| Box::new(HandlerError::Hash(err)))?;
        let hashed_password = HashedPassword(hash);
        Ok(hashed_password)
    }

    /// Verify password submitted by user at login with HS256 hashed password stored in db.
    pub fn verify_hashed_password_and_password(
        hashed_password: &HashedPassword,
        password: &TextPassword,
    ) -> HandlerResult<bool> {
        let is_verified = argon2::verify_encoded(hashed_password.as_str(), password.as_str().as_bytes());
        match is_verified {
            Ok(true) => Ok(true),
            Ok(false) => Err(Box::new(HandlerError::Hash(Error::DecodingFail))),
            Err(err) => Err(Box::new(HandlerError::Hash(err))),
        }
    }
}

impl EnvVar for Hash {
    /// Set a static lifetime [`ENV`].
    fn get_env() -> &'static Env {
        Env::get_env()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_hashed_password_ok() {
        let password = String::from("secretPassword");
        let text_password = TextPassword(password);
        let result = Hash::generate_hashed_password(&text_password);
        assert!(result.is_ok());
    }

    #[test]
    fn verify_hashed_password_and_password_ok() {
        let password = String::from("secretPassword");
        let text_password = TextPassword(password);
        let hashed_password = Hash::generate_hashed_password(&text_password).unwrap();
        let result = Hash::verify_hashed_password_and_password(&hashed_password, &text_password);
        assert!(result.is_ok());
    }

    #[test]
    fn verify_hashed_password_and_password_err() {
        let password = String::from("secretPassword");
        let text_password = TextPassword(password);
        let hashed_password = HashedPassword(String::from(
            "$2a$12$BSul3QNaH9FahdqlxfnejuM7Y0Ptm8q9kcBSpuJqWjS0j4DCwTdzb",
        ));
        let result = Hash::verify_hashed_password_and_password(&hashed_password, &text_password);
        assert!(result.is_err());
    }
}
