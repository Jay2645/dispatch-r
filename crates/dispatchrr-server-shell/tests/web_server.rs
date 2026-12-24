//! Sends requests to a running server the way a browser does.

use std::error::Error;
use std::net::{SocketAddr, TcpListener};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::response::IntoResponse;
use axum::routing::get;
use dispatchrr_server_shell::entry_point::PlainHttp;
use dispatchrr_server_shell::web_server::{guard, serve};
use http::{Request, StatusCode};
use hyper_util::rt::TokioIo;
use tokio::io::{AsyncReadExt, AsyncWriteExt, copy, split};
use tokio::net::TcpStream;
use tokio::time::{Instant, advance, timeout};
use tower::ServiceExt;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

fn entry_point() -> PlainHttp {
    PlainHttp {
        own_addresses: vec!["trains.example".to_owned()],
        local_networks: Vec::new(),
    }
}

fn pages() -> Router {
    Router::new()
        .route("/", get(async || "Welcome aboard"))
        .route("/live", get(repeat_everything))
}

// Accepts a WebSocket and sends back every byte that arrives.
async fn repeat_everything(mut request: Request<Body>) -> impl IntoResponse {
    let connection = hyper::upgrade::on(&mut request);
    tokio::spawn(async move {
        let connection = TokioIo::new(connection.await.ok()?);
        let (mut from_browser, mut to_browser) = split(connection);
        copy(&mut from_browser, &mut to_browser).await.ok()
    });
    let headers = [("connection", "upgrade"), ("upgrade", "websocket")];
    (StatusCode::SWITCHING_PROTOCOLS, headers)
}

async fn answer_to(host: &str, path: &str) -> TestResult<String> {
    let request = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
    answer_to_text(&request).await
}

async fn connect() -> TestResult<TcpStream> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let browser = TcpStream::connect(listener.local_addr()?).await?;
    tokio::spawn(serve(listener, entry_point(), pages()));
    Ok(browser)
}

// Returns everything that the server sends before it closes the connection.
async fn answer_to_text(request: &str) -> TestResult<String> {
    let mut browser = connect().await?;
    browser.write_all(request.as_bytes()).await?;
    let mut answer = Vec::new();
    timeout(Duration::from_secs(90), browser.read_to_end(&mut answer)).await??;
    Ok(String::from_utf8_lossy(&answer).into_owned())
}

#[tokio::test]
async fn a_browser_at_home_gets_the_page() -> TestResult {
    let answer = answer_to("trains.example", "/").await?;
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert!(answer.ends_with("Welcome aboard"), "{answer}");

    Ok(())
}

#[tokio::test]
async fn a_refused_request_gets_nothing() -> TestResult {
    for path in ["/", "/missing"] {
        let answer = answer_to("attacker.example", path).await?;
        assert!(answer.starts_with("HTTP/1.1 403"), "{answer}");
        assert!(answer.contains("frame-ancestors 'none'"), "{answer}");
        assert!(answer.ends_with("\r\n\r\n"), "{answer}");
    }

    Ok(())
}

#[tokio::test]
async fn a_request_from_the_internet_is_refused() -> TestResult {
    let source: SocketAddr = "203.0.113.9:5000".parse()?;
    let pages = guard(entry_point(), pages()).layer(MockConnectInfo(source));
    let request = Request::get("/").header("host", "trains.example");
    let answer = pages.oneshot(request.body(Body::empty())?).await?;
    assert_eq!(answer.status(), StatusCode::FORBIDDEN);

    Ok(())
}

// Every HTTP/2 connection opens with the same greeting and then a list of
// settings. The test sends an empty list. See RFC 9113, section 3.4.
const HTTP2_START: &str = "PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n\0\0\0\x04\0\0\0\0\0";

// Asks for the page at `/` over HTTP/2. In HTTP/2, a number can replace the
// name of a common header. See RFC 7541, appendix A, for the numbers.
fn http2_request(host: &str) -> TestResult<String> {
    let host_size = char::from(u8::try_from(host.len())?);
    let method = "\x02\x03GET";
    let path = "\x04\x01/";
    let scheme = "\x06\x04http";
    let address = format!("\x01{host_size}{host}\x0f\x17{host_size}{host}");
    let headers = [method, path, scheme, &address].concat();
    let size = char::from(u8::try_from(headers.len())?);
    Ok(format!(
        "{HTTP2_START}\0\0{size}\x01\x05\0\0\0\x01{headers}"
    ))
}

// The test's clock jumps ahead whenever the program has nothing to do.
#[tokio::test(start_paused = true)]
async fn an_idle_connection_is_closed() -> TestResult {
    let page_only = "GET / HTTP/1.1\r\nHost: trains.example\r\n\r\n";

    for (request, page, limit) in [
        ("", "", 30),
        ("GET / HTTP/1.1\r\nHost:", "", 30),
        (page_only, "Welcome aboard", 30),
        (HTTP2_START, "", 30),
        // The server waits 30 seconds, asks whether the device is still there,
        // and then waits another 30 seconds for the answer.
        (&http2_request("trains.example")?, "Welcome aboard", 60),
    ] {
        let start = Instant::now();
        let answer = answer_to_text(request).await?;
        let wait = start.elapsed().as_secs();
        assert!(answer.contains(page), "{request:?}: {answer}");
        assert!((limit..limit + 2).contains(&wait), "{request:?}: {wait} s");
    }

    Ok(())
}

#[tokio::test(start_paused = true)]
async fn an_http2_request_for_another_address_is_refused() -> TestResult {
    let answer = answer_to_text(&http2_request("attacker.example")?).await?;
    assert!(!answer.contains("Welcome aboard"), "{answer}");

    Ok(())
}

fn web_socket_request(host: &str, origin: &str) -> String {
    let request = format!("GET /live HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{origin}\r\n");
    request + "Connection: Upgrade\r\nUpgrade: websocket\r\n\r\n"
}

#[tokio::test(start_paused = true)]
async fn a_web_socket_carries_data_after_a_long_silence() -> TestResult {
    let mut browser = connect().await?;
    let request = web_socket_request("trains.example", "trains.example");
    browser.write_all(request.as_bytes()).await?;
    let mut answer = String::new();

    while !answer.ends_with("\r\n\r\n") {
        answer.push(browser.read_u8().await?.into());
    }

    assert!(answer.starts_with("HTTP/1.1 101"), "{answer}");

    advance(Duration::from_secs(600)).await;
    browser.write_all(b"All aboard").await?;
    let mut echo = [0; 10];
    browser.read_exact(&mut echo).await?;
    assert_eq!(&echo, b"All aboard");

    Ok(())
}

#[tokio::test(start_paused = true)]
async fn another_website_cannot_open_a_web_socket() -> TestResult {
    for (host, origin) in [
        ("trains.example", "attacker.example"),
        ("attacker.example", "attacker.example"),
    ] {
        let request = web_socket_request(host, origin) + "All aboard";
        let answer = answer_to_text(&request).await?;
        assert!(answer.starts_with("HTTP/1.1 403"), "{answer}");
        assert!(!answer.contains("All aboard"), "{answer}");
    }

    Ok(())
}

#[tokio::test]
async fn a_page_can_add_its_own_rules() -> TestResult {
    let own_rule = [("content-security-policy", "script-src 'self'")];
    let pages = Router::new().route("/", get(async move || (own_rule, "")));
    let source: SocketAddr = "127.0.0.1:5000".parse()?;
    let pages = guard(entry_point(), pages).layer(MockConnectInfo(source));
    let request = Request::get("/").header("host", "trains.example");
    let answer = pages.oneshot(request.body(Body::empty())?).await?;
    let rules = answer.headers().get_all("content-security-policy");
    let rules: Vec<_> = rules.iter().collect();
    assert_eq!(rules, ["script-src 'self'", "frame-ancestors 'none'"]);

    Ok(())
}

#[tokio::test]
async fn other_websites_cannot_show_the_page() -> TestResult {
    let answer = answer_to("trains.example", "/").await?;

    for header in [
        "cross-origin-resource-policy: same-origin",
        "content-security-policy: frame-ancestors 'none'",
        "x-content-type-options: nosniff",
    ] {
        assert!(answer.contains(header), "{answer}");
    }

    Ok(())
}
