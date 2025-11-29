#![cfg_attr(rustfmt, rustfmt_skip)]

/// [`Helpers`] unit struct.
pub struct Helpers;

impl Helpers {
    /// Split a string slice into a string vector.
    pub fn create_string_vector(target: &str) -> Vec<String> {
        let vec: Vec<String> = target
            .split(',')
            .map(String::from)
            .collect();
        vec
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_string_vector() {
        let string = String::from("foo,bar");
        let string_vector: Vec<String> = vec![String::from("foo"), String::from("bar")];
        let expected_string_vector = Helpers::create_string_vector(&string);
        assert_eq!(string_vector, expected_string_vector);
    }
}
