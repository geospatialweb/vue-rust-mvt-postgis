use salvo::{
    Depot, Request, Response, Writer, async_trait,
    http::{
        StatusCode,
        header::{CONTENT_TYPE, HeaderValue},
    },
};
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
        Self::Type(r#type)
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
#[async_trait]
impl<T> Writer for Payload<T>
where
    T: Serialize + Send,
{
    /// Set response status code and render the [`Payload`] data.
    #[inline]
    async fn write(mut self, _req: &mut Request, _depot: &mut Depot, res: &mut Response) {
        res.headers_mut()
           .insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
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
