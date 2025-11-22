use garde::Validate;

use crate::{
    env::Env,
    errors::ResponseError,
    helpers,
    model::{Layer, User},
    types::ValidationResult,
};

/// [`Validation`] unit struct.
pub struct Validation;

impl Validation {
    /// Validate layer query params with [`garde`] field constraints in the Layer struct.
    pub fn validate_layer(layer: &Layer) -> ValidationResult {
        if layer.validate().is_err() {
            return Err(Box::new(ResponseError::LayerValidation));
        }
        let env = Env::get_env();
        let layers = helpers::create_string_vector(&env.table_layers);
        let tables = [&layers[0], &layers[1], &layers[2]];
        if !tables.contains(&&layer.table.to_string()) {
            return Err(Box::new(ResponseError::LayerValidation));
        }
        validate_role(&layer.role)?;
        Ok(())
    }

    /// Validate user query params with [`garde`] field constraints in the User struct.
    pub fn validate_user(user: &User) -> ValidationResult {
        if user.validate().is_err() {
            return Err(Box::new(ResponseError::UserValidation));
        }
        validate_role(&user.role)?;
        Ok(())
    }
}

/// Validate role with a vector of valid roles.
fn validate_role(role: &str) -> ValidationResult {
    let env = Env::get_env();
    let aud = helpers::create_string_vector(&env.jwt_audience);
    let roles = [&aud[0], &aud[1]];
    if !roles.contains(&&role.to_string()) {
        return Err(Box::new(ResponseError::RoleValidation));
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
        let layer = Layer::new(&columns, &table, &role);
        let result = Validation::validate_layer(&layer);
        assert!(result.is_ok());
    }

    // #[test]
    // fn validate_layer_err() {
    //     let columns = String::from("name,description,geom");
    //     let table = String::from("offices");
    //     let role = String::from("user");
    //     let layer = Layer::new(&columns, &table, &role);
    //     let result = Validation::validate_layer(&layer);
    //     assert!(matches!(result, Err(Box::new(LayerValidation))));
    // }

    #[test]
    fn validate_user_ok() {
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password = String::from("secretPassword");
        let text_password = TextPassword(password);
        let user = User::new(&Some(&username), &Some(&text_password), &role);
        let result = Validation::validate_user(&user);
        assert!(result.is_ok());
    }

    #[test]
    fn validate_user_no_password_ok() {
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let user = User::new(&Some(&username), &None, &role);
        let result = Validation::validate_user(&user);
        assert!(result.is_ok());
    }

    #[test]
    fn validate_user_no_username_ok() {
        let role = String::from("user");
        let user = User::new(&None, &None, &role);
        let result = Validation::validate_user(&user);
        assert!(result.is_ok());
    }

    // #[test]
    // fn validate_user_err() {
    //     let role = String::from("user");
    //     let username = String::from("foobar.com"); // must be email format
    //     let password = String::from("secretPassword");
    //     let text_password = TextPassword(password);
    //     let user = User::new(&Some(&username), &Some(&text_password), &role);
    //     let result = Validation::validate_user(&user);
    //     assert!(matches!(result, Err(Box::new(UserValidation))));
    // }

    #[test]
    fn validate_role_ok() {
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let user = User::new(&Some(&username), &None, &role);
        let result = Validation::validate_user(&user);
        assert!(result.is_ok());
    }

    // #[test]
    // fn validate_role_err() {
    //     let role = String::from("test");
    //     let username = String::from("foo@bar.com");
    //     let user = User::new(&Some(&username), &None, &role);
    //     let result = Validation::validate_user(&user);
    //     assert!(matches!(result, Err(Box::new(RoleValidation))));
    // }
}
