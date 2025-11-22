use argon2::{Config, Error};

use crate::{
    env::Env,
    errors::ResponseError,
    password::{HashedPassword, TextPassword},
    types::HashResult,
};

/// [`Hash`] unit struct.
pub struct Hash;

impl Hash {
    /// Generate HS256 hashed password from [`TextPassword`] plain text.
    pub fn generate_hashed_password(password: &TextPassword) -> HashResult<HashedPassword> {
        let env = Env::get_env();
        let hash = argon2::hash_encoded(
            password.as_str().as_bytes(),
            env.hash_salt.as_bytes(),
            &Config::default(),
        )
        .map_err(|err| Box::new(ResponseError::Argon2(err)))?;
        Ok(HashedPassword(hash))
    }

    /// Verify password submitted by user at login with HS256 hashed password stored in db.
    pub fn verify_hashed_password_and_password(
        hashed_password: &HashedPassword,
        password: &TextPassword,
    ) -> HashResult<bool> {
        let is_verified = argon2::verify_encoded(hashed_password.as_str(), password.as_str().as_bytes());
        match is_verified {
            Ok(true) => Ok(true),
            Ok(false) => Err(Box::new(ResponseError::Argon2(Error::DecodingFail))),
            Err(err) => Err(Box::new(ResponseError::Argon2(err))),
        }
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

    // #[test]
    // fn verify_hashed_password_and_password_err() {
    //     let password = String::from("secretPassword");
    //     let text_password = TextPassword(password);
    //     let hashed_password = String::from("$2b$12$OaGlXlV/drI7Zdf4kX32YOU6OZIO9I4hWWkx/TNybgI9tBsP/6EM6");
    //     let result = Hash::verify_hashed_password_and_password(&HashedPassword(hashed_password), &text_password);
    //     let error = Box::new(Argon2(DecodingFail));
    //     assert!(matches!(result, error));
    // }
}
