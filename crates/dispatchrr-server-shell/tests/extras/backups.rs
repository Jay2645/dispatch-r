//! Tests how Dispatch-R names backups and which ones it deletes. The rules come
//! from section 6 of `docs/architecture/0007-saving-changes-to-a-layout.md`.

use std::path::{Path, PathBuf};

use dispatchrr_core::PermanentId;
use dispatchrr_server_shell::extras::backups::{BackupError, backup_path, outdated_backups};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

const CARS: &str = "operations/OperationsCarRoster.xml";
const ID: &str = "3m2vhcx4n7k2e";

fn at(time: &str) -> OffsetDateTime {
    OffsetDateTime::parse(time, &Rfc3339).unwrap()
}

fn id() -> PermanentId {
    ID.parse().unwrap()
}

fn backup(time: &str) -> PathBuf {
    backup_path(Path::new(CARS), at(time), id()).unwrap()
}

/// Returns the times of the backups that stay. `times` has to end with the time
/// of the newest backup.
fn kept_at(now: &str, times: &[&'static str]) -> Vec<&'static str> {
    let backups: Vec<_> = times.iter().map(|time| backup(time)).collect();
    let outdated = outdated_backups(&backups, backups.last().unwrap(), at(now));

    times
        .iter()
        .copied()
        .filter(|time| !outdated.contains(&backup(time)))
        .collect()
}

#[test]
fn a_backup_has_the_path_and_the_type_of_its_file() {
    let expected = format!("dispatch-r/backups/{CARS}/2026-12-24T18-30-05Z.{ID}.xml");
    assert_eq!(backup("2026-12-24T18:30:05.7Z"), Path::new(&expected));
    assert_eq!(backup("2026-12-24T12:30:05-06:00"), Path::new(&expected));
}

#[test]
fn a_file_with_no_type_has_a_backup_with_no_type() {
    let path = backup_path(Path::new("notes"), at("2026-12-24T18:30:05Z"), id()).unwrap();
    let expected = format!("dispatch-r/backups/notes/2026-12-24T18-30-05Z.{ID}");
    assert_eq!(path, Path::new(&expected));
}

#[test]
fn a_backup_never_leaves_the_backup_folder() {
    let time = at("2026-12-24T18:30:05Z");
    let folder = Path::new("dispatch-r/backups");

    for outside in [
        "../cars.xml",
        "operations/../../cars.xml",
        "/srv/cars.xml",
        "",
    ] {
        let path = backup_path(Path::new(outside), time, id());
        let error = path.unwrap_err();
        assert!(matches!(&error, BackupError::NotInTheLayout(file) if file == Path::new(outside)));
        assert!(error.to_string().contains(outside), "{error}");
    }

    let inside = backup_path(Path::new("./cars.xml"), time, id()).unwrap();
    assert!(
        inside.starts_with(folder.join("cars.xml")),
        "{}",
        inside.display()
    );
}

#[test]
fn a_time_with_no_date_in_utc_is_an_error() {
    let after_the_last_day = at("9999-12-31T23:30:00-01:00");
    let error = backup_path(Path::new(CARS), after_the_last_day, id()).unwrap_err();
    assert!(matches!(error, BackupError::NoSuchDay(_)));
    assert!(error.to_string().contains("9999-12-31"), "{error}");
}

#[test]
fn the_first_backup_of_each_hour_and_the_newest_one_stay_for_a_day() {
    let times = [
        "2026-12-24T17:05:00Z",
        "2026-12-24T17:40:00Z",
        "2026-12-24T18:00:00Z",
        "2026-12-24T18:20:00Z",
        "2026-12-24T18:30:00Z",
    ];
    let kept = kept_at("2026-12-24T18:30:00Z", &times);
    assert_eq!(kept, [times[0], times[2], times[4]]);
}

#[test]
fn after_a_day_only_the_first_backup_of_each_day_stays() {
    let times = [
        "2026-12-22T09:00:00Z",
        "2026-12-22T10:00:00Z",
        "2026-12-23T09:00:00Z",
        "2026-12-23T10:00:00Z",
        "2026-12-23T12:00:00Z",
        "2026-12-24T12:00:00Z",
    ];
    // The third backup of December 23 is exactly a day old.
    let kept = kept_at("2026-12-24T12:00:00Z", &times);
    assert_eq!(kept, [times[0], times[2], times[4], times[5]]);
}

#[test]
fn a_backup_from_a_day_stays_for_thirty_days() {
    let times = [
        "2026-11-24T11:59:59Z",
        "2026-11-25T12:00:00Z",
        "2026-12-24T12:00:00Z",
    ];
    let kept = kept_at("2026-12-25T12:00:00Z", &times);
    assert_eq!(kept, [times[1], times[2]]);
}

#[test]
fn the_newest_backup_stays_even_if_it_is_very_old() {
    let times = ["2020-01-01T12:00:00Z", "2020-01-01T12:30:00Z"];
    assert_eq!(kept_at("2026-12-25T12:00:00Z", &times), [times[1]]);
}

#[test]
fn a_wrong_clock_does_not_delete_the_newest_backup() {
    // The clock was a year ahead when the first two backups were made.
    let times = [
        "2027-12-24T18:10:00Z",
        "2027-12-24T18:20:00Z",
        "2026-12-24T18:30:00Z",
        "2026-12-24T18:40:00Z",
    ];
    let kept = kept_at("2026-12-24T18:40:00Z", &times);
    assert_eq!(kept, [times[0], times[2], times[3]]);
}

#[test]
fn an_old_backup_of_a_file_with_no_type_is_deleted() {
    let notes = |time| backup_path(Path::new("notes"), at(time), id()).unwrap();
    let old = notes("2020-01-01T12:00:00Z");
    let newest = notes("2026-12-24T18:30:00Z");

    let outdated = outdated_backups(
        &[old.clone(), newest.clone()],
        &newest,
        at("2026-12-24T18:30:00Z"),
    );
    assert_eq!(outdated, [old]);
}

#[test]
fn a_backup_of_another_file_stays() {
    let time = at("2020-01-01T12:00:00Z");
    let of_the_engines = backup_path(Path::new("operations/engines.xml"), time, id()).unwrap();
    let newest = backup("2026-12-24T18:30:00Z");

    let outdated = outdated_backups(&[of_the_engines], &newest, at("2026-12-24T18:30:00Z"));
    assert_eq!(outdated, Vec::<PathBuf>::new());
}

#[test]
fn the_files_that_a_person_put_there_stay() {
    let folder = Path::new("dispatch-r/backups").join(CARS);
    let theirs = [
        "before the show.xml".to_owned(),
        "2020-01-01T12-00-00Z.xml".to_owned(),
        format!("2020-01-01T12-00-00Z.{ID}.xml.bak"),
        format!("2020-01-01T12-00-00Z.{ID}.txt"),
        format!("2020-01-01.{ID}.xml"),
    ]
    .map(|name| folder.join(name));
    let newest = backup("2026-12-24T18:30:00Z");

    let outdated = outdated_backups(&theirs, &newest, at("2026-12-24T18:30:00Z"));
    assert_eq!(outdated, Vec::<PathBuf>::new());
}
