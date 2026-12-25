//! A module can prepare an answer before a browser asks for it. For example,
//! the list of cars and locomotives can be 9 MB long. The function
//! [`prepared_answer`] returns an [`AnswerSource`] for the module and a
//! [`Router`] for the web server.
//!
//! The module turns a value into JSON once, and each browser gets a copy of
//! that JSON. While a browser waits, the server only compresses and sends the
//! JSON. If a browser already has the newest JSON, the server replies with
//! status 304 and an empty answer.
//!
//! The caller must add the router to the pages of
//! [`serve`](crate::web_server::serve). That function refuses any device
//! outside the local network.
//!
//! [tower-http](https://github.com/tower-rs/tower-http) can send a file with
//! the headers that status 304 needs. These answers are not files, so this
//! module makes the headers itself.

use std::error::Error;
use std::hash::{DefaultHasher, Hash, Hasher};

use axum::Router;
use axum::extract::State;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use bytes::Bytes;
use headers::{CacheControl, ContentType, ETag, HeaderMapExt, IfNoneMatch};
use http::{HeaderMap, StatusCode};
use serde::Serialize;
use tokio::sync::watch;
use tower_http::compression::CompressionLayer;

type BoxedError = Box<dyn Error + Send + Sync>;

// If the module has not prepared an answer yet, the value is `None`.
type Answer = Option<Prepared>;

// The server clones the answer for each request. The clones share the bytes.
#[derive(Debug, Clone)]
struct Prepared {
    json: Bytes,
    etag: ETag,
}

impl Prepared {
    // The `ETag` is a hash of the JSON. If the server restarts and the JSON is
    // the same, the `ETag` is the same too. A new version of the server can
    // make a different `ETag`. The browser then downloads the same JSON again.
    //
    // The server can send the JSON with or without gzip. Both answers have the
    // same `ETag`, although their bytes are different. If answers with
    // different bytes share an `ETag`, HTTP calls the `ETag` weak. A weak
    // `ETag` starts with `W/`.
    fn new(json: Bytes) -> Result<Self, BoxedError> {
        let mut hasher = DefaultHasher::new();
        json.hash(&mut hasher);
        let etag = format!("W/\"{:016x}\"", hasher.finish()).parse::<ETag>()?;
        Ok(Prepared { json, etag })
    }
}

/// A module uses this type to replace or remove its answer.
#[derive(Debug)]
pub struct AnswerSource(watch::Sender<Answer>);

impl AnswerSource {
    /// Turns `value` into JSON and replaces the answer. For a long value, this
    /// takes time. Call this function on a thread that does not answer
    /// browsers.
    ///
    /// # Errors
    ///
    /// Returns an error if `value` cannot be turned into JSON. The server then
    /// keeps the old answer.
    pub fn replace(&self, value: &impl Serialize) -> Result<(), BoxedError> {
        let json = Bytes::from(serde_json::to_vec(value)?);
        self.0.send_replace(Some(Prepared::new(json)?));
        Ok(())
    }

    /// Removes the answer. Until the next [`replace`](Self::replace), a browser
    /// gets status 503.
    pub fn remove(&self) {
        self.0.send_replace(None);
    }
}

/// Sets up an answer for one address, such as `/api/v0/equipment/items`. If a
/// browser accepts gzip, the router compresses the answer.
///
/// # Panics
///
/// Panics if `address` does not start with `/`.
// TODO: Dispatch-R has no sign-in yet. Anyone on the local network can ask for
// the answer. Once people can sign in, check the permission of each person.
pub fn prepared_answer(address: &str) -> (AnswerSource, Router) {
    let (sender, receiver) = watch::channel(None);
    let router = Router::new()
        .route(address, get(send_answer))
        .with_state(receiver)
        .layer(CompressionLayer::new());
    (AnswerSource(sender), router)
}

async fn send_answer(State(answer): State<watch::Receiver<Answer>>, asked: HeaderMap) -> Response {
    let Some(prepared) = answer.borrow().clone() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };

    // The browser keeps a copy of the answer. If the answer has the header
    // `no-cache`, the browser asks the server before each use of the copy. The
    // server then checks whether the copy is still the newest. If a page needs
    // the answer without a connection, the page must save the answer itself.
    let mut headers = HeaderMap::new();
    headers.typed_insert(CacheControl::new().with_no_cache());
    headers.typed_insert(prepared.etag.clone());

    let browser_has_it = asked
        .typed_get::<IfNoneMatch>()
        .is_some_and(|tags| !tags.precondition_passes(&prepared.etag));

    if browser_has_it {
        return (StatusCode::NOT_MODIFIED, headers).into_response();
    }

    headers.typed_insert(ContentType::json());
    (headers, prepared.json).into_response()
}
