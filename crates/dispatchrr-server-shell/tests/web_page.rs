//! Requests the files of a small web page.

use std::error::Error;

use axum::body::{Body, to_bytes};
use dispatchrr_server_shell::web_page::web_page;
use http::{HeaderMap, Request, StatusCode};
use rust_embed::RustEmbed;
use tower::ServiceExt;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

#[derive(RustEmbed)]
#[folder = "tests/web_page"]
struct TestPage;

async fn answer_to(path: &str) -> TestResult<(StatusCode, HeaderMap, String)> {
    let request = Request::get(path).body(Body::empty())?;
    let answer = web_page::<TestPage>().oneshot(request).await?;
    let (parts, body) = answer.into_parts();
    let text = String::from_utf8(to_bytes(body, usize::MAX).await?.to_vec())?;
    Ok((parts.status, parts.headers, text))
}

#[tokio::test]
async fn the_first_page_is_always_checked_for_changes() -> TestResult {
    for path in ["/", "/index.html"] {
        let (status, headers, text) = answer_to(path).await?;
        assert_eq!(status, StatusCode::OK);
        assert!(headers["content-type"].to_str()?.ends_with("html"));
        assert_eq!(headers["cache-control"], "no-cache");
        assert!(text.contains("<h1>Test page</h1>"), "{text}");
    }

    Ok(())
}

#[tokio::test]
async fn a_browser_keeps_the_other_files() -> TestResult {
    let (status, headers, text) = answer_to("/assets/page.js").await?;
    assert_eq!(status, StatusCode::OK);
    assert!(headers["content-type"].to_str()?.ends_with("javascript"));
    assert_eq!(headers["cache-control"], "max-age=31536000, immutable");
    assert!(text.contains("The page is running."), "{text}");

    Ok(())
}

#[tokio::test]
async fn an_unknown_file_is_not_found() -> TestResult {
    let (status, _, text) = answer_to("/assets/missing.js").await?;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(text, "");

    Ok(())
}

#[tokio::test]
async fn files_are_compressed_for_browsers() -> TestResult {
    let request = Request::get("/assets/page.js").header("accept-encoding", "gzip");
    let answer = web_page::<TestPage>()
        .oneshot(request.body(Body::empty())?)
        .await?;
    assert_eq!(answer.headers()["content-encoding"], "gzip");

    Ok(())
}
