use salvo::{
    Scribe,
    http::{HeaderValue, Response, StatusCode, header},
};
use serde::Serialize;
use serde_json::json;

/// Payload data generic types.
#[derive(Serialize)]
#[serde(untagged)]
pub enum PayloadType<T> {
    Type(T),
}

impl<T> From<T> for PayloadType<T> {
    /// Convert source type into Payload generic type <T>.
    fn from(r#type: T) -> Self {
        PayloadType::Type(r#type)
    }
}

/// Response PayloadType<T> data and status code.
pub struct Payload<T> {
    data: PayloadType<T>,
    status_code: StatusCode,
}

impl<T> Payload<T> {
    /// Create new Payload.
    pub fn new(data: PayloadType<T>, status_code: StatusCode) -> Self {
        Self { data, status_code }
    }
}

#[rustfmt::skip]
impl<T: Serialize> Scribe for Payload<T> {
    /// Set response header & status code and write Payload data.
    fn render(self, res: &mut Response) {
        res.headers_mut()
           .insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
        res.status_code(self.status_code)
           .render(json!(&self.data).to_string());
    }
}
