//! Tests for the change log. The tests use the change from the example request
//! in section 2 of `docs/architecture/0012-the-public-interface.md`.

use std::error::Error;
use std::path::Path;

use dispatchrr_core::RequestStamp;
use dispatchrr_server_shell::extras::change_log::{
    ChangeLogError, LoggedChange, LoggedRequest, LoggedSender, read_log,
};
use dispatchrr_server_shell::extras::layout_file::SaveMark;
use serde_json::{Value, json};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

const EARLIER: &str = "2026-12-24T18:30:00Z";
const LATER: &str = "2026-12-24T19:00:00Z";

/// The request and its fingerprint are the same as in the tests of the crate
/// dispatchrr-core. The `sha256sum` program printed the fingerprint.
const FINGERPRINT: &str = "8d3a5afdc40e8400183a96b141da8ddaf783760c9b9741d6984138771cdac5af";

fn request() -> Value {
    json!({
        "id": "3mbq2x5kz7c2a",
        "layout": "3lzy4tq2wsk2b",
        "changes": [{
            "type": "equipment/change-item",
            "record": "3m2vhd6pcfs2e",
            "was": { "place": "3m2vhcx4n7k2e", "shopTrack": null },
            "now": { "place": "3m2vhcz6r2s2e" }
        }]
    })
}

fn saved(at: &str) -> LoggedRequest {
    let request = request();
    let change = &request["changes"][0];

    LoggedRequest {
        saved_at: OffsetDateTime::parse(at, &Rfc3339).unwrap(),
        save_mark: SaveMark([0xab; 16]),
        request: RequestStamp::of(&request).unwrap(),
        sender: LoggedSender::Person("3m2vhb7w5jq2e".parse().unwrap()),
        changes: vec![LoggedChange {
            kind: "equipment/change-item".to_owned(),
            record: "3m2vhd6pcfs2e".parse().unwrap(),
            was: Some(change["was"].clone()),
            now: Some(change["now"].clone()),
        }],
    }
}

#[test]
fn a_saved_request_is_one_line_with_every_fact_of_the_change() {
    let contents = saved(EARLIER).add_to(None).unwrap();
    let text = String::from_utf8(contents).unwrap();
    assert_eq!(text.find('\n'), Some(text.len() - 1));

    let line: Value = serde_json::from_str(&text).unwrap();
    let expected = json!({
        "saved_at": EARLIER,
        "save_mark": "ab".repeat(16),
        "request": { "id": "3mbq2x5kz7c2a", "fingerprint": FINGERPRINT },
        "sender": { "person": "3m2vhb7w5jq2e" },
        "changes": request()["changes"],
    });
    assert_eq!(line, expected);
}

#[test]
fn a_later_request_goes_after_the_earlier_ones() {
    let first = saved(EARLIER).add_to(None).unwrap();
    let both = saved(LATER).add_to(Some(&first)).unwrap();
    assert!(both.starts_with(&first));
    assert_eq!(read_log(&both).unwrap(), [saved(EARLIER), saved(LATER)]);
}

#[test]
fn a_file_without_its_last_line_break_loses_nothing() {
    let first = saved(EARLIER).add_to(None).unwrap();
    let edited = first.trim_ascii_end();
    let both = saved(LATER).add_to(Some(edited)).unwrap();
    assert_eq!(read_log(&both).unwrap(), [saved(EARLIER), saved(LATER)]);
}

#[test]
fn an_addition_has_no_old_values_and_a_deletion_has_no_new_values() {
    let mut addition = saved(EARLIER);
    addition.changes[0].was = None;
    let mut deletion = saved(LATER);
    deletion.changes[0].now = None;

    let contents = addition.add_to(None).unwrap();
    let contents = deletion.add_to(Some(&contents)).unwrap();
    let text = String::from_utf8(contents.clone()).unwrap();
    let lines: Vec<_> = text.lines().collect();
    assert!(!lines[0].contains("\"was\""), "{text}");
    assert!(!lines[1].contains("\"now\""), "{text}");
    assert_eq!(read_log(&contents).unwrap(), [addition, deletion]);
}

#[test]
fn a_line_that_cannot_be_read_is_reported_by_its_number() {
    let good = saved(EARLIER).add_to(None).unwrap();
    let mut contents = good.clone();
    contents.extend(b"\n{ \"saved_at\": \"yesterday\" }\n");
    contents.extend(good);

    let error = read_log(&contents).unwrap_err();
    assert!(matches!(error, ChangeLogError::Unreadable(3, _)));
    assert!(error.source().is_some());
    let message = error.to_string();
    assert!(message.contains("line 3"), "{message}");
}

#[test]
fn a_field_that_this_program_does_not_have_is_not_dropped() {
    let line = String::from_utf8(saved(EARLIER).add_to(None).unwrap()).unwrap();
    let in_line = line.replacen('{', "{\"weather\":\"rain\",", 1);
    let in_request = line.replacen("\"request\":{", "\"request\":{\"weather\":\"rain\",", 1);
    assert_ne!(in_request, line);
    let in_change = line.replacen("[{", "[{\"weather\":\"rain\",", 1);

    for contents in [in_line, in_request, in_change] {
        let error = read_log(contents.as_bytes()).unwrap_err();
        assert!(matches!(error, ChangeLogError::Unreadable(1, _)));
    }
}

#[test]
fn every_computer_uses_the_same_file_for_the_same_moment() {
    let late_evening_in_chicago = saved("2026-12-24T19:30:00-06:00");
    let same_moment_in_utc = saved("2026-12-25T01:30:00Z");
    let file = Path::new("dispatch-r/changes/2026-12-25.jsonl");
    assert_eq!(late_evening_in_chicago.log_file().unwrap(), file);
    assert_eq!(same_moment_in_utc.log_file().unwrap(), file);
}

#[test]
fn a_time_after_the_last_day_is_an_error() {
    let after_the_last_day = saved("9999-12-31T23:30:00-01:00");
    let error = after_the_last_day.log_file().unwrap_err();
    assert!(matches!(error, ChangeLogError::NoSuchDay(_)));
    assert!(error.source().is_none());
    let message = error.to_string();
    assert!(message.contains("9999-12-31"), "{message}");
}
