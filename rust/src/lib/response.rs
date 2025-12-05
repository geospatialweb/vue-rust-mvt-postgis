use salvo::{Response, Scribe, http::StatusCode};
use serde::Serialize;
use serde_json::json;

/// [`PayloadType<T>`] generic enum.
#[derive(Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PayloadType<T> {
    Type(T),
}

impl<T> From<T> for PayloadType<T> {
    /// Convert source type into a [`PayloadType<T>`] enum.
    #[inline]
    fn from(r#type: T) -> Self {
        PayloadType::Type(r#type)
    }
}

/// [`Payload<T>`] struct with data and status code fields.
#[derive(Debug, PartialEq)]
pub struct Payload<T> {
    data: PayloadType<T>,
    status_code: StatusCode,
}

impl<T> Payload<T> {
    /// Create a new [`Payload<T>`].
    #[inline]
    pub fn new(data: PayloadType<T>, status_code: StatusCode) -> Self {
        Self { data, status_code }
    }
}

#[rustfmt::skip]
impl<T: Serialize> Scribe for Payload<T> {
    /// Set response status code and write Payload data.
    #[inline]
    fn render(self, res: &mut Response) {
        res.status_code(self.status_code)
           .render(json!(&self.data).to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{model::User, password::TextPassword};

    #[rustfmt::skip]
    #[test]
    fn new_payload() {
        let role = String::from("user");
        let username = String::from("foo@bar.com");
        let password: Option<TextPassword> = None;
        let user = User { username, password, role };
        let payload = Payload {
            data: PayloadType::Type(user.clone()),
            status_code: StatusCode::OK,
        };
        let result = Payload::new(user.into(), StatusCode::OK);
        assert_eq!(result, payload);
    }
}
