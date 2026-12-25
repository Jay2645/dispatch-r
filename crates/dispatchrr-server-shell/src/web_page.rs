//! Dispatch-R's web page is built into the server program. This module finds
//! the file that a browser asks for.
//!
//! TODO: compare this module with
//! [memory-serve](https://github.com/tweedegolf/memory-serve) and
//! [static-serve](https://github.com/M4SS-Code/static-serve). If one of them
//! does the whole job, use that crate and delete the code here that does the
//! same work. Dispatch-R then has less code to look after.

use axum::Router;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use http::header::{CACHE_CONTROL, CONTENT_TYPE};
use http::{StatusCode, Uri};
use rust_embed::RustEmbed;
use tower_http::compression::CompressionLayer;

const FIRST_PAGE: &str = "index.html";

/// When a browser asks for a file, this function looks it up in `Files` and
/// sends it back. The address `/` gives `index.html`.
pub fn web_page<Files: RustEmbed + 'static>() -> Router {
    // Browsers accept gzip over plain http. They accept Brotli only over https.
    let gzip = CompressionLayer::new();
    Router::new().fallback(get(send_file::<Files>)).layer(gzip)
}

async fn send_file<Files: RustEmbed>(uri: Uri) -> Response {
    let path = match uri.path().trim_start_matches('/') {
        "" => FIRST_PAGE,
        path => path,
    };

    let Some(file) = Files::get(path) else {
        return StatusCode::NOT_FOUND.into_response();
    };

    // Each time someone opens the page, the browser gets `index.html` from the
    // server again. The browser saves every other file and uses its saved copy
    // for a year. Dioxus (https://dioxuslabs.com/) builds these files. When the
    // contents of a file change, Dioxus gives the file a new name.
    let cache = match path {
        FIRST_PAGE => "no-cache",
        _ => "max-age=31536000, immutable",
    };

    let headers = [
        (CONTENT_TYPE, file.metadata.mimetype()),
        (CACHE_CONTROL, cache),
    ];
    (headers, file.data).into_response()
}
