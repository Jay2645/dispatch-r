//! The example request comes from section 2 of record 0012. We typed the
//! request by hand as [RFC 8785](https://www.rfc-editor.org/rfc/rfc8785)
//! describes. The `sha256sum` program then printed the expected fingerprint.

use dispatchrr_core::{RequestError, RequestFingerprint, RequestStamp};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const EXAMPLE: &str = r#"{
  "id": "3mbq2x5kz7c2a",
  "layout": "3lzy4tq2wsk2b",
  "changes": [
    {
      "type": "equipment/change_item",
      "record": "3m2vhd6pcfs2e",
      "was": { "place": "3m2vhcx4n7k2e", "shop_track": null },
      "now": { "place": "3m2vhcz6r2s2e" }
    }
  ]
}"#;
/// The example request as RFC 8785 writes it, without any line break.
const CANONICAL: &str = concat!(
    r#"{"changes":[{"now":{"place":"3m2vhcz6r2s2e"},"#,
    r#""record":"3m2vhd6pcfs2e","type":"equipment/change_item","#,
    r#""was":{"place":"3m2vhcx4n7k2e","shop_track":null}}],"#,
    r#""id":"3mbq2x5kz7c2a","layout":"3lzy4tq2wsk2b"}"#,
);
const EXAMPLE_FINGERPRINT: &str =
    "a35078f4d4a55e6beae6b9b134ed669383c844133fba7edcd61ce60bfa34873f";

/// Reads the example request. If `EXAMPLE` is not JSON, the test that calls
/// this function fails.
fn example() -> Value {
    serde_json::from_str(EXAMPLE).unwrap_or_default()
}

/// The fingerprint of a request that has a readable ID.
fn fingerprint(request: &Value) -> Option<RequestFingerprint> {
    RequestStamp::of(request)
        .ok()
        .map(|stamp| stamp.fingerprint)
}

#[test]
fn a_stamp_is_saved_with_the_fingerprint_in_hex() -> Result<(), RequestError> {
    let stamp = RequestStamp::of(&example())?;
    let saved = json!({ "id": "3mbq2x5kz7c2a", "fingerprint": EXAMPLE_FINGERPRINT });

    assert_eq!(serde_json::to_value(stamp).ok(), Some(saved.clone()));
    assert_eq!(serde_json::from_value(saved).ok(), Some(stamp));
    Ok(())
}

#[test]
fn a_damaged_saved_fingerprint_is_refused() {
    for damaged in ["", "8d3a", &"g".repeat(64), &"a".repeat(66)] {
        let read: Result<RequestFingerprint, _> = serde_json::from_value(json!(damaged));
        assert!(read.is_err(), "{damaged}");
    }
}

#[test]
fn order_white_space_and_the_agreed_field_do_not_count() -> Result<(), serde_json::Error> {
    let reordered: Value = serde_json::from_str(
        r#"{"changes":[{"now":{"place":"3m2vhcz6r2s2e"},"was":{"shop_track":null,"place":"3m2vhcx4n7k2e"},"record":"3m2vhd6pcfs2e","type":"equipment/change_item"}],"layout":"3lzy4tq2wsk2b","id":"3mbq2x5kz7c2a"}"#,
    )?;
    let mut agreed = example();
    agreed["agreed"] = json!(["a train would no longer pick up a car"]);

    assert!(fingerprint(&example()).is_some());
    assert_eq!(fingerprint(&reordered), fingerprint(&example()));
    assert_eq!(fingerprint(&agreed), fingerprint(&example()));
    Ok(())
}

#[test]
fn a_number_counts_by_its_value() -> Result<(), serde_json::Error> {
    let with_price = |price: &str| -> Result<Value, serde_json::Error> {
        let mut request = example();
        request["changes"][0]["now"]["price"] = serde_json::from_str(price)?;
        Ok(request)
    };

    assert!(fingerprint(&with_price("12")?).is_some());
    assert_eq!(
        fingerprint(&with_price("12")?),
        fingerprint(&with_price("12.0")?)
    );
    assert_ne!(
        fingerprint(&with_price("12")?),
        fingerprint(&with_price("\"12\"")?)
    );
    Ok(())
}

#[test]
fn any_other_difference_changes_the_fingerprint() {
    let changes: [(&str, Value); 5] = [
        ("/id", json!("3mbq2x5kz7c2b")),
        ("/layout", json!("3lzy4tq2wsk2c")),
        ("/changes/0/now/place", json!("3m2vhcz6r2s2f")),
        ("/changes/0/type", json!("equipment/delete_item")),
        // The fingerprint leaves out `agreed` only at the top level of a
        // request.
        (
            "/changes/0/now",
            json!({ "place": "3m2vhcz6r2s2e", "agreed": [] }),
        ),
    ];

    for (place, value) in changes {
        let mut request = example();
        *request.pointer_mut(place).unwrap() = value;
        let after = fingerprint(&request);
        assert!(after.is_some(), "{place}");
        assert_ne!(after, fingerprint(&example()), "{place}");
    }
}

#[test]
fn an_unwritable_request_keeps_its_cause() {
    let cause = serde_json::from_str::<Value>("").unwrap_err();
    let text = cause.to_string();
    let error = RequestError::Unwritable(cause);

    assert_eq!(
        error.to_string(),
        format!("the request could not be written: {text}")
    );
    assert_eq!(
        std::error::Error::source(&error).map(ToString::to_string),
        Some(text)
    );
}

#[test]
fn a_request_without_a_readable_id_is_refused() {
    for request in [
        json!(null),
        json!([]),
        json!({}),
        json!({ "id": 7 }),
        json!({ "id": "not an ID" }),
    ] {
        let read = RequestStamp::of(&request);
        assert!(matches!(read, Err(RequestError::NoId)), "{request}");
    }

    assert_eq!(
        RequestError::NoId.to_string(),
        "the request has no readable ID"
    );
}

#[test]
fn the_expected_fingerprint_is_the_hash_of_the_canonical_text() {
    let written = serde_json_canonicalizer::to_string(&example()).ok();
    let hash = hex::encode(Sha256::digest(CANONICAL));

    assert_eq!(written.as_deref(), Some(CANONICAL));
    assert_eq!(hash, EXAMPLE_FINGERPRINT);
}

#[test]
fn a_whole_number_of_2_to_the_53rd_or_more_is_refused() {
    let with_count = |text: &str| {
        let mut request = example();
        request["changes"][0]["now"]["count"] = serde_json::from_str(text)?;
        Ok::<_, serde_json::Error>(RequestStamp::of(&request))
    };

    for text in ["9007199254740991", "-9007199254740991"] {
        assert!(matches!(with_count(text), Ok(Ok(_))), "{text}");
    }

    for text in [
        "9007199254740992",
        "-9007199254740992",
        "9007199254740993.0",
        // These numbers do not fit in any integer type.
        "18446744073709551616",
        "-9223372036854775809",
        "1e20",
    ] {
        let read = with_count(text);
        assert!(
            matches!(read, Ok(Err(RequestError::NumberTooLarge))),
            "{text}"
        );
    }

    assert_eq!(
        RequestError::NumberTooLarge.to_string(),
        "a number in the request is too large"
    );
}
