//! These tests ask for a prepared answer the way a browser does.

use std::collections::BTreeMap;
use std::error::Error;

use axum::Router;
use axum::body::{Body, to_bytes};
use dispatchrr_server_shell::prepared_answer::prepared_answer;
use headers::{ETag, HeaderMapExt};
use http::{HeaderMap, Request, StatusCode};
use serde_json::json;
use tower::ServiceExt;

type TestResult<T = ()> = Result<T, Box<dyn Error + Send + Sync>>;

const ADDRESS: &str = "/api/v0/test/items";

async fn ask(
    pages: &Router,
    headers: &[(&str, &str)],
) -> TestResult<(StatusCode, HeaderMap, String)> {
    let mut request = Request::get(ADDRESS);

    for (name, value) in headers {
        request = request.header(*name, *value);
    }

    let answer = pages.clone().oneshot(request.body(Body::empty())?).await?;
    let (parts, body) = answer.into_parts();
    let text = String::from_utf8_lossy(&to_bytes(body, usize::MAX).await?).into_owned();
    Ok((parts.status, parts.headers, text))
}

fn etag_of(headers: &HeaderMap) -> TestResult<ETag> {
    headers.typed_get().ok_or("the answer has no ETag".into())
}

#[tokio::test]
async fn a_browser_that_has_the_newest_list_gets_no_body() -> TestResult {
    let (source, pages) = prepared_answer(ADDRESS);
    source.replace(&json!({"cars": ["PHW 10"]}))?;

    let (status, headers, text) = ask(&pages, &[]).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers["content-type"], "application/json");
    assert_eq!(headers["cache-control"], "no-cache");
    assert_eq!(text, r#"{"cars":["PHW 10"]}"#);

    let etag = headers["etag"].to_str()?.to_owned();
    let (status, headers, text) = ask(&pages, &[("if-none-match", &etag)]).await?;
    assert_eq!(status, StatusCode::NOT_MODIFIED);
    assert_eq!(headers["etag"], etag.as_str());
    assert_eq!(headers["cache-control"], "no-cache");
    assert_eq!(text, "");

    source.replace(&json!({"cars": ["PHW 11"]}))?;
    let (status, headers, text) = ask(&pages, &[("if-none-match", &etag)]).await?;
    assert_eq!(status, StatusCode::OK);
    assert_ne!(headers["etag"], etag.as_str());
    assert_eq!(text, r#"{"cars":["PHW 11"]}"#);

    Ok(())
}

#[tokio::test]
async fn there_is_no_answer_before_the_first_one_or_after_it_is_removed() -> TestResult {
    let (source, pages) = prepared_answer(ADDRESS);
    let status = |pages| async move { ask(&pages, &[]).await.map(|answer| answer.0) };
    assert_eq!(
        status(pages.clone()).await?,
        StatusCode::SERVICE_UNAVAILABLE
    );

    source.replace(&json!([]))?;
    assert_eq!(status(pages.clone()).await?, StatusCode::OK);

    source.remove();
    assert_eq!(status(pages).await?, StatusCode::SERVICE_UNAVAILABLE);

    Ok(())
}

#[tokio::test]
async fn two_servers_give_the_same_list_the_same_etag() -> TestResult {
    let mut etags = Vec::new();

    for cars in [["PHW 10"], ["PHW 10"], ["PHW 11"]] {
        let (source, pages) = prepared_answer(ADDRESS);
        source.replace(&json!(cars))?;
        etags.push(etag_of(&ask(&pages, &[]).await?.1)?);
    }

    assert_eq!(etags[0], etags[1]);
    assert_ne!(etags[0], etags[2]);

    Ok(())
}

#[tokio::test]
async fn a_compressed_answer_has_the_etag_of_the_plain_one() -> TestResult {
    let (source, pages) = prepared_answer(ADDRESS);
    source.replace(&json!({"cars": vec!["PHW 10"; 20]}))?;
    let gzip = [("accept-encoding", "gzip")];

    let (_, plain, _) = ask(&pages, &[]).await?;
    let (_, compressed, _) = ask(&pages, &gzip).await?;
    assert_eq!(compressed["content-encoding"], "gzip");
    let etag = etag_of(&plain)?;
    assert_eq!(etag_of(&compressed)?, etag);
    assert!(etag.is_weak());

    let tag = plain["etag"].to_str()?;
    let again = [gzip[0], ("if-none-match", tag)];
    assert_eq!(ask(&pages, &again).await?.0, StatusCode::NOT_MODIFIED);

    Ok(())
}

// JSON cannot have a pair of numbers as a key.
#[tokio::test]
async fn a_value_that_cannot_be_json_does_not_replace_the_answer() -> TestResult {
    let (source, pages) = prepared_answer(ADDRESS);
    source.replace(&json!(["PHW 10"]))?;

    assert!(source.replace(&BTreeMap::from([((1, 2), 3)])).is_err());
    assert_eq!(ask(&pages, &[]).await?.2, r#"["PHW 10"]"#);

    Ok(())
}
