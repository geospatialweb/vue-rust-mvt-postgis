use garde::Validate;

use crate::{
    env::Env,
    errors::HandlerError,
    helpers::Helpers,
    model::{Layer, User},
    traits::{EnvVar, Helper},
    types::HandlerResult,
};

/// [`Validation`] unit struct.
pub struct Validation;

impl Validation {
    /// Validate layer query params with [`garde`] field constraints in the Layer struct.
    pub fn validate_layer(layer: &Layer) -> HandlerResult<()> {
        if layer.validate().is_err() {
            return Err(Box::new(HandlerError::LayerValidation));
        }
        let env = Self::get_env();
        let layers = Self::create_string_vector(&env.table_layers);
        let tables = [&layers[0], &layers[1], &layers[2]];
        if !tables.contains(&&layer.table.to_string()) {
            return Err(Box::new(HandlerError::LayerValidation));
        }
        validate_role(&layer.role)?;
        Ok(())
    }

    /// Validate user query params with [`garde`] field constraints in the User struct.
    pub fn validate_user(user: &User) -> HandlerResult<()> {
        if user.validate().is_err() {
            return Err(Box::new(HandlerError::UserValidation));
        }
        validate_role(&user.role)?;
        Ok(())
    }
}

impl EnvVar for Validation {
    // Set a static lifetime [`ENV`].
    fn get_env() -> &'static Env {
        Env::get_env()
    }
}

impl Helper for Validation {
    fn create_string_vector(target: &str) -> Vec<String> {
        Helpers::create_string_vector(target)
    }
}

/// Validate role with a vector of valid roles.
fn validate_role(role: &str) -> HandlerResult<()> {
    let env = Validation::get_env();
    let aud = Validation::create_string_vector(&env.jwt_audience);
    let roles = [&aud[0], &aud[1]];
    if !roles.contains(&&role.to_string()) {
        return Err(Box::new(HandlerError::RoleValidation));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::password::TextPassword;

    #[test]
    fn validate_layer_ok() {
        let columns = String::from("name,description,geom");
        let table = String::from("office");
        let role = String::from("user");
        let layer = Layer { columns, table, role };
        let result = Validation::validate_layer(&layer);
        assert!(result.is_ok());
    }

    #[test]
    fn validate_layer_err() {
        let columns = String::from("name,description,geom");
        let table = String::from("offices");
        let role = String::from("user");
        let layer = Layer { columns, table, role };
        let result = Validation::validate_layer(&layer);
        assert!(result.is_err());
    }

    #[rustfmt::skip]
    #[test]
    fn validate_user_ok_password() {
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password = Some(TextPassword(String::from("secretPassword")));
        let user = User { username, password, role };
        let result = Validation::validate_user(&user);
        assert!(result.is_ok());
    }

    #[rustfmt::skip]
    #[test]
    fn validate_user_ok_no_password() {
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password: Option<TextPassword> = None;
        let user = User { username, password, role };
        let result = Validation::validate_user(&user);
        assert!(result.is_ok());
    }

    #[test]
    fn validate_user_err() {
        let role = String::from("user");
        let username = String::from("foobar.com"); // must be email format
        let password: Option<TextPassword> = None;
        let user = User {
            username,
            password,
            role,
        };
        let result = Validation::validate_user(&user);
        assert!(result.is_err());
    }

    #[test]
    fn validate_role_ok() {
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password: Option<TextPassword> = None;
        let user = User {
            username,
            password,
            role,
        };
        let result = Validation::validate_user(&user);
        assert!(result.is_ok());
    }

    #[test]
    fn validate_role_err() {
        let role = String::from("test");
        let username = String::from("foo@bar.com");
        let password: Option<TextPassword> = None;
        let user = User {
            username,
            password,
            role,
        };
        let result = Validation::validate_user(&user);
        assert!(result.is_err());
    }
}
