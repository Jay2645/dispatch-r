//! Sends requests to a running server the way a browser does.

use std::error::Error;
use std::net::{SocketAddr, TcpListener};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::routing::get;
use dispatchrr_server_shell::entry_point::PlainHttp;
use dispatchrr_server_shell::web_server::{guard, serve};
use http::{Request, StatusCode};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tower::ServiceExt;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

fn entry_point() -> PlainHttp {
    PlainHttp {
        own_addresses: vec!["trains.example".to_owned()],
        local_networks: Vec::new(),
    }
}

fn pages() -> Router {
    Router::new().route("/", get(async || "Welcome aboard"))
}

async fn answer_to(host: &str, path: &str) -> TestResult<String> {
    let request = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
    answer_to_text(&request).await
}

// Returns everything that the server sends before it closes the connection.
async fn answer_to_text(request: &str) -> TestResult<String> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let mut browser = TcpStream::connect(listener.local_addr()?).await?;
    let server = tokio::spawn(serve(listener, entry_point(), pages()));

    browser.write_all(request.as_bytes()).await?;
    let mut answer = String::new();
    timeout(Duration::from_secs(60), browser.read_to_string(&mut answer)).await??;

    server.abort();
    Ok(answer)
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

// The test's clock jumps ahead whenever the program has nothing to do.
#[tokio::test(start_paused = true)]
async fn an_idle_connection_is_closed() -> TestResult {
    let page_only = "GET / HTTP/1.1\r\nHost: trains.example\r\n\r\n";

    let http2 = "PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n\0\0\0\x04\0\0\0\0\0";

    for request in ["", "GET / HTTP/1.1\r\nHost:", page_only, http2] {
        answer_to_text(request).await?;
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
