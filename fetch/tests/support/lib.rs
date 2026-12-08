//! A stand-in for what ahornblatt's guest glue gives a tool (ABI v2): `config()`, `url_encode`,
//! `HttpRequest` and `HttpResponse`. `HttpRequest::send` takes the next answer queued with
//! `reply` and records the request for `requests`; nothing goes to the network. State is per
//! thread, so tests do not disturb each other.

use std::cell::RefCell;

use serde_json::Value;

thread_local! {
    static CONFIG: RefCell<Value> = const { RefCell::new(Value::Null) };
    static ANSWERS: RefCell<Vec<Result<HttpResponse, String>>> = const { RefCell::new(Vec::new()) };
    static SENT: RefCell<Vec<Sent>> = const { RefCell::new(Vec::new()) };
}

/// A request the tool sent.
#[derive(Debug, Clone, PartialEq)]
pub struct Sent {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
}

impl Sent {
    /// The body as JSON.
    pub fn json(&self) -> Value {
        serde_json::from_str(self.body.as_deref().expect("the request has a body")).unwrap()
    }
}

/// Sets the package `config` of this test.
pub fn set_config(value: Value) {
    CONFIG.with(|slot| *slot.borrow_mut() = value);
}

pub fn config() -> Value {
    CONFIG.with(|slot| slot.borrow().clone())
}

/// Queues the answer of the next request.
pub fn reply(status: u16, body: &str) {
    ANSWERS.with(|queue| {
        queue.borrow_mut().push(Ok(HttpResponse {
            status,
            headers: Vec::new(),
            body: body.to_owned(),
            base64: false,
            truncated: false,
        }))
    });
}

/// Queues the answer of the next request with response headers.
pub fn reply_with_headers(status: u16, headers: &[(&str, &str)], body: &str) {
    ANSWERS.with(|queue| {
        queue.borrow_mut().push(Ok(HttpResponse {
            status,
            headers: headers.iter().map(|(n, v)| ((*n).to_owned(), (*v).to_owned())).collect(),
            body: body.to_owned(),
            base64: false,
            truncated: false,
        }))
    });
}

/// Queues a truncated answer.
pub fn reply_truncated(status: u16, body: &str) {
    ANSWERS.with(|queue| {
        queue.borrow_mut().push(Ok(HttpResponse {
            status,
            headers: Vec::new(),
            body: body.to_owned(),
            base64: false,
            truncated: true,
        }))
    });
}

/// Queues a refusal or transport error for the next request.
pub fn fail(text: &str) {
    ANSWERS.with(|queue| queue.borrow_mut().push(Err(text.to_owned())));
}

/// The requests sent so far in this test.
pub fn requests() -> Vec<Sent> {
    SENT.with(|sent| sent.borrow().clone())
}

/// Same as the guest glue.
pub fn url_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

pub struct HttpRequest {
    method: String,
    url: String,
    headers: Vec<(String, String)>,
    body: Option<String>,
}

pub struct HttpResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub base64: bool,
    pub truncated: bool,
}

impl HttpRequest {
    pub fn new(method: &str, url: &str) -> Self {
        Self { method: method.to_owned(), url: url.to_owned(), headers: Vec::new(), body: None }
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }

    pub fn body(mut self, text: impl Into<String>) -> Self {
        self.body = Some(text.into());
        self
    }

    pub fn json(self, value: &Value) -> Self {
        self.header("Content-Type", "application/json").body(value.to_string())
    }

    pub fn send(self) -> Result<HttpResponse, String> {
        SENT.with(|sent| {
            sent.borrow_mut().push(Sent {
                method: self.method,
                url: self.url,
                headers: self.headers,
                body: self.body,
            })
        });
        ANSWERS.with(|queue| {
            let mut queue = queue.borrow_mut();
            if queue.is_empty() {
                Err("the test queued no answer for this request".to_owned())
            } else {
                queue.remove(0)
            }
        })
    }
}
