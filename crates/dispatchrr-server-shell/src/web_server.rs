//! This module sends Dispatch-R's web pages to browsers on the local network.
//! [`PlainHttp`] refuses requests that come from outside the local network.

use std::io;
use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::{ConnectInfo, Request, State};
use axum::middleware::{Next, from_fn_with_state, map_response};
use axum::response::{IntoResponse, Response};
use http::header::{CONTENT_SECURITY_POLICY, HeaderName, X_CONTENT_TYPE_OPTIONS};
use http::{HeaderValue, StatusCode};

use crate::entry_point::PlainHttp;

// A phone that leaves the network does not close its connection. Without a time
// limit, those connections would pile up until the server could not open more.
const LONGEST_WAIT_FOR_A_REQUEST: Duration = Duration::from_secs(30);

/// Runs the web server over plain http. The server runs until the program
/// stops.
///
/// # Errors
///
/// Returns an error if the server cannot use the listener.
// TODO: Limit how many connections one device can open. A device that opens
// hundreds of them can keep other people off the server.
pub async fn serve(listener: TcpListener, entry_point: PlainHttp, pages: Router) -> io::Result<()> {
    let pages = guard(entry_point, pages);
    let service = pages.into_make_service_with_connect_info::<SocketAddr>();

    // `axum::serve` would keep an idle connection open forever. The time limits
    // below close idle connections. WebSockets stay open.
    //
    // TODO: Close a phone's WebSocket after the phone leaves the network. Each
    // phone that leaves adds another dead WebSocket, and they pile up until the
    // server restarts.
    let mut server = axum_server::from_tcp(listener)?
        .first_request_timeout(LONGEST_WAIT_FOR_A_REQUEST)
        .accept_error_handler(|_, error| tracing::warn!("could not open a connection: {error}"));
    let limits = server.http_builder();
    limits
        .http1()
        .header_read_timeout(LONGEST_WAIT_FOR_A_REQUEST);
    // The `http1_only` setting of axum-server turns off HTTP/2, but it also
    // turns off WebSockets. Screens need WebSockets for live updates, so HTTP/2
    // stays on and gets a time limit too.
    limits
        .http2()
        .keep_alive_interval(LONGEST_WAIT_FOR_A_REQUEST)
        .keep_alive_timeout(LONGEST_WAIT_FOR_A_REQUEST);
    server.serve(service).await
}

/// Makes the server check every request before it sends a page.
pub fn guard(entry_point: PlainHttp, pages: Router) -> Router {
    pages
        .layer(from_fn_with_state(Arc::new(entry_point), check))
        .layer(map_response(keep_to_own_pages))
}

// TODO: Show a translated page that explains why the request was refused. The
// browser shows an empty page when the server refuses a request.
async fn check(
    State(entry_point): State<Arc<PlainHttp>>,
    ConnectInfo(source): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    let (parts, body) = request.into_parts();

    if let Err(refusal) = entry_point.check(source.ip(), &parts) {
        tracing::warn!("refused a request from {source}: {refusal}");
        return StatusCode::FORBIDDEN.into_response();
    }

    next.run(Request::from_parts(parts, body)).await
}

// Another website could load pictures and scripts from this server, or show our
// pages inside a frame. These headers tell the browser to block that.
async fn keep_to_own_pages(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(
        HeaderName::from_static("cross-origin-resource-policy"),
        HeaderValue::from_static("same-origin"),
    );
    headers.append(
        CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("frame-ancestors 'none'"),
    );
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    response
}
