//! Tests the note that a save writes. The expected values come from section 2
//! of `docs/architecture/0007-saving-changes-to-a-layout.md`.

use std::path::{Path, PathBuf};

use dispatchrr_core::PermanentId;
use dispatchrr_layout_save::{FileFingerprint, OldFile, SaveJob, SaveNote, SaveStep};

/// `printf 'old cars' | sha256sum` printed this hash.
const OLD_CARS_HASH: &str = "0460624f02e98dcd9fbf9bc65b2cc85bd87bd65333e6d2e989032784e5c9f89e";

#[test]
fn the_note_lists_every_file_and_can_be_read_back() {
    let id: PermanentId = "2222222222222".parse().unwrap();
    let old = OldFile {
        fingerprint: FileFingerprint::of(b"old cars"),
        copy: "extras/backups/cars.xml".into(),
        is_kept: true,
    };
    let replaced = SaveStep {
        path: "cars.xml".into(),
        old: Some(old),
        new: Some(b"new cars".to_vec()),
    };
    let created = SaveStep {
        path: "engines.xml".into(),
        old: None,
        new: Some(b"new engines".to_vec()),
    };
    let job = SaveJob {
        id,
        used: Vec::new(),
        steps: vec![replaced, created],
        changes: serde_json::Value::Null,
    };

    let note = SaveNote::of(&job);
    let text = serde_json::to_string(&note).unwrap();

    assert_eq!(serde_json::from_str::<SaveNote>(&text).unwrap(), note);
    assert_eq!(note.id, id);
    assert!(text.contains(OLD_CARS_HASH), "{text}");
    let [cars, engines] = note.files.as_slice() else {
        panic!("{text}");
    };
    assert_eq!(cars.change.name, PathBuf::from("cars.xml"));
    let new_file = format!("cars.xml.{id}.dispatch-r-new");
    assert_eq!(cars.change.new_file, PathBuf::from(new_file));
    let kept_file = format!("cars.xml.{id}.dispatch-r-old");
    assert_eq!(cars.change.kept_file, PathBuf::from(kept_file));
    assert_eq!(cars.change.old, Some(FileFingerprint::of(b"old cars")));
    assert_eq!(cars.change.new, Some(FileFingerprint::of(b"new cars")));
    assert_eq!(cars.copy, Some(PathBuf::from("extras/backups/cars.xml")));
    assert!(cars.is_kept);
    assert_eq!(engines.change.old, None);
    assert_eq!(engines.copy, None);
    assert!(!engines.is_kept);
}

#[test]
fn the_note_holds_the_changes_of_the_save() {
    let changes = serde_json::json!([{ "car": "SP 1234", "track": "Team track" }]);
    let job = SaveJob {
        id: "2222222222222".parse().unwrap(),
        used: Vec::new(),
        steps: Vec::new(),
        changes: changes.clone(),
    };

    let text = serde_json::to_string(&SaveNote::of(&job)).unwrap();

    let read_back: SaveNote = serde_json::from_str(&text).unwrap();
    assert_eq!(read_back.changes, changes);
}

/// The note of an unfinished save is read again later, so its keys must not
/// change by accident.
#[test]
fn the_note_of_a_new_file_has_these_keys_in_json() {
    let id: PermanentId = "2222222222222".parse().unwrap();
    let created = SaveStep {
        path: "cars.xml".into(),
        old: None,
        new: Some(b"old cars".to_vec()),
    };
    let job = SaveJob {
        id,
        used: Vec::new(),
        steps: vec![created],
        changes: serde_json::Value::Null,
    };

    let note = serde_json::to_value(SaveNote::of(&job)).unwrap();

    let file = serde_json::json!({
        "name": "cars.xml",
        "new_file": "cars.xml.2222222222222.dispatch-r-new",
        "kept_file": "cars.xml.2222222222222.dispatch-r-old",
        "old": null,
        "new": OLD_CARS_HASH,
        "copy": null,
        "is_kept": false,
    });
    let expected = serde_json::json!({
        "id": "2222222222222",
        "files": [file],
        "changes": null,
    });
    assert_eq!(note, expected);
}

/// Windows joins two names with `\`, and Linux reads that as part of a name.
#[test]
fn the_note_writes_one_slash_between_the_names_of_a_path() {
    let id: PermanentId = "2222222222222".parse().unwrap();
    let old = OldFile {
        fingerprint: FileFingerprint::of(b"old cars"),
        copy: "backups//cars.xml".into(),
        is_kept: false,
    };
    let replaced = SaveStep {
        path: Path::new("roster").join("cars.xml"),
        old: Some(old),
        new: None,
    };
    let outside = SaveStep {
        path: "/elsewhere/cars.xml".into(),
        old: None,
        new: Some(b"new cars".to_vec()),
    };
    let job = SaveJob {
        id,
        used: Vec::new(),
        steps: vec![replaced, outside],
        changes: serde_json::Value::Null,
    };

    let note = serde_json::to_value(SaveNote::of(&job)).unwrap();

    let files = &note["files"];
    assert_eq!(files[0]["name"], "roster/cars.xml");
    let new_file = "roster/cars.xml.2222222222222.dispatch-r-new";
    assert_eq!(files[0]["new_file"], new_file);
    let kept_file = "roster/cars.xml.2222222222222.dispatch-r-removed";
    assert_eq!(files[0]["kept_file"], kept_file);
    assert_eq!(files[0]["copy"], "backups/cars.xml");
    assert_eq!(files[1]["name"], "/elsewhere/cars.xml");
}
