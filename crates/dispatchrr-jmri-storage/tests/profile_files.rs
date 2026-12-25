//! These tests make small [JMRI](https://www.jmri.org/) profiles in memory and
//! look for the layout's files.

mod common;

use std::io;
use std::path::{Path, PathBuf};

use common::{LAYOUT, MemoryFiles};
use dispatchrr_equipment::{EquipmentFolders, EquipmentStorage, ReadError};
use dispatchrr_jmri_storage::{JmriStorage, JmriStorageError};

const SHARED: &str = "profile/profile.properties";
const COMPUTER: &str = "profile/computer-1/profile.properties";
const OLDER: &str = "profile.properties";
const INVALID: &str = "key=\\u12";
const NO_SETTINGS: &str = "# A comment\n";

fn storage() -> JmriStorage {
    JmriStorage {
        computer: Some("computer-1".to_owned()),
        settings: Some(in_layout("settings")),
        home: Some(in_layout("home")),
        program: Some(in_layout("program")),
    }
}

fn in_layout(path: &str) -> PathBuf {
    Path::new(LAYOUT).join(path)
}

fn found(storage: &JmriStorage, files: &MemoryFiles) -> Result<[PathBuf; 4], ReadError> {
    let files = storage.find_files(files)?;
    Ok([
        files.locations,
        files.cars,
        files.locomotives,
        files.roster?,
    ])
}

fn files_in(user_files: &str, roster_folder: &str) -> [PathBuf; 4] {
    [
        in_layout(user_files).join("operations/OperationsLocationRoster.xml"),
        in_layout(user_files).join("operations/OperationsCarRoster.xml"),
        in_layout(user_files).join("operations/OperationsEngineRoster.xml"),
        in_layout(roster_folder).join("roster.xml"),
    ]
}

fn folders(user_files: &str, roster: &str) -> EquipmentFolders {
    let user_files = Some(in_layout(user_files));
    EquipmentFolders {
        places: user_files.clone(),
        cars: user_files.clone(),
        locomotives: user_files,
        dcc: Some(in_layout(roster)),
    }
}

fn problem(files: &MemoryFiles) -> Option<ReadError> {
    storage().find_files(files).err()
}

// Each error message starts with a path, so the user can tell where to look.
fn starts_with(error: &ReadError, path: &str) -> bool {
    let path = in_layout(path);
    let path: PathBuf = path.components().collect();
    error.to_string().starts_with(&path.display().to_string())
}

// This test never makes an operations folder. We still expect to get the paths.
#[test]
fn the_shared_settings_say_where_the_files_are() {
    let cases = [
        ("program:my-trains", "program/my-trains"),
        ("preference:trains", "home/my-files/trains"),
        ("", "home/my-files"),
    ];

    for (roster, roster_folder) in cases {
        let settings = format!(
            "jmri-implementation.user-files=home:my-files\njmri-jmrit-roster.directory={roster}"
        );
        let files = MemoryFiles::new(&[(SHARED, &settings)])
            .with_folder("home/my-files")
            .with_folder(roster_folder);

        let expected = files_in("home/my-files", roster_folder);
        assert_eq!(found(&storage(), &files).unwrap(), expected);
        assert_eq!(
            storage().folders(&files),
            folders("home/my-files", roster_folder)
        );
    }
}

#[test]
fn the_named_computers_settings_are_used() {
    let shared = "jmri-implementation.user-files=settings:all-computers";
    let computer = "jmri-implementation.user-files=settings:this-computer";
    let files = MemoryFiles::new(&[(SHARED, shared), (COMPUTER, computer)])
        .with_folder("settings/this-computer")
        .with_folder("settings/all-computers");
    let cases = [
        (Some("computer-1"), "settings/this-computer"),
        (Some("computer-2"), "settings/all-computers"),
        (None, "settings/all-computers"),
    ];

    for (id, folder) in cases {
        let storage = JmriStorage {
            computer: id.map(str::to_owned),
            ..storage()
        };
        assert_eq!(found(&storage, &files).unwrap(), files_in(folder, folder));
    }
}

#[test]
fn an_older_profile_keeps_its_files_in_the_profile_folder() {
    let files = MemoryFiles::new(&[(OLDER, "jmri-implementation.user-files=profile:files")]);
    assert_eq!(found(&storage(), &files).unwrap(), files_in("", ""));
}

#[test]
fn a_folder_with_neither_form_of_settings_is_not_a_profile() {
    let empty = MemoryFiles::new(&[]).with_folder("");
    let missing_shared = MemoryFiles::new(&[(OLDER, ""), (COMPUTER, "")]);

    for files in [empty, missing_shared] {
        let error = problem(&files).unwrap();
        let not_a_profile = error.downcast_ref();
        assert!(
            matches!(not_a_profile, Some(JmriStorageError::NotAProfile(path))
            if path == Path::new(LAYOUT))
        );
        assert!(starts_with(&error, ""));
        assert!(error.source().is_none());
        assert_eq!(storage().folders(&files), EquipmentFolders::default());
    }
}

#[test]
fn a_missing_profile_folder_is_an_error() {
    let error = problem(&MemoryFiles::new(&[])).unwrap();
    let error = error.downcast_ref::<JmriStorageError>();
    assert!(matches!(error, Some(JmriStorageError::MissingFolder(path))
        if path == Path::new(LAYOUT)));
}

#[test]
fn a_settings_file_that_cannot_be_read_is_an_error() {
    let cases = [(SHARED, OLDER), (COMPUTER, SHARED), (OLDER, "notes.txt")];

    for (unreadable, other_file) in cases {
        let files = MemoryFiles::new(&[(other_file, NO_SETTINGS)]).with_unreadable(unreadable);
        let error = problem(&files).unwrap();
        assert!(starts_with(&error, unreadable));
        let path: PathBuf = in_layout(unreadable).components().collect();
        let shown = path.display().to_string();
        assert_eq!(error.to_string().matches(&shown).count(), 1);
        assert!(error.is::<io::Error>());
    }
}

#[test]
fn an_empty_settings_file_is_an_error() {
    let shared_is_empty = vec![(SHARED, "")];
    let computer_is_empty = vec![(SHARED, NO_SETTINGS), (COMPUTER, "")];

    for (files, empty) in [(shared_is_empty, SHARED), (computer_is_empty, COMPUTER)] {
        let error = problem(&MemoryFiles::new(&files)).unwrap();
        assert!(starts_with(&error, empty));
        assert!(matches!(
            error.downcast_ref(),
            Some(JmriStorageError::EmptyFile(_))
        ));
    }
}

#[test]
fn settings_that_cannot_be_used_are_an_error() {
    let relative = "jmri-implementation.user-files=trains";
    let computer_is_invalid = vec![(SHARED, NO_SETTINGS), (COMPUTER, INVALID)];
    let cases = [
        (vec![(SHARED, INVALID)], SHARED),
        (computer_is_invalid, "per-computer"),
        (vec![(SHARED, relative)], "jmri-implementation.user-files"),
    ];

    for (files, problem_text) in cases {
        let error = problem(&MemoryFiles::new(&files)).unwrap();
        let cause = error.source().unwrap().to_string();
        assert!(starts_with(&error, ""));
        assert!(error.to_string().contains(problem_text));
        assert!(error.to_string().ends_with(&cause));
    }
}

#[test]
fn a_prefix_needs_a_folder_on_this_computer() {
    let setting = "jmri-implementation.user-files=home:my-files";
    let files = MemoryFiles::new(&[(SHARED, setting)]).with_folder("home/my-files");
    let error = JmriStorage::default().find_files(&files).unwrap_err();
    assert!(error.to_string().ends_with("no folder was given for home:"));
}

const USER_FILES_ON_DRIVE: (&str, &str) = (SHARED, "jmri-implementation.user-files=profile:drive");

#[test]
fn a_user_files_folder_that_is_missing_is_an_error() {
    let error = problem(&MemoryFiles::new(&[USER_FILES_ON_DRIVE])).unwrap();
    assert!(starts_with(&error, "drive"));
    let missing_folder = error.downcast_ref();
    assert!(
        matches!(missing_folder, Some(JmriStorageError::MissingFolder(path))
        if *path == in_layout("drive"))
    );
}

// A module can ask the server shell to list a folder. If the path leads to a
// file, the shell returns an error. `MemoryFiles` must return an error too.
#[test]
fn a_file_where_the_user_files_folder_should_be_is_an_error() {
    let files = MemoryFiles::new(&[USER_FILES_ON_DRIVE, ("drive", "")]);
    let error = problem(&files).unwrap();
    assert!(starts_with(&error, "drive"));
    assert!(error.is::<io::Error>());
}

#[test]
fn a_user_files_folder_that_cannot_be_read_is_an_error() {
    let files = MemoryFiles::new(&[USER_FILES_ON_DRIVE]).with_unreadable("drive");
    let error = problem(&files).unwrap();
    assert!(starts_with(&error, "drive"));
    assert!(error.is::<io::Error>());
}

#[test]
fn the_operations_files_are_found_without_a_roster_folder() {
    let no_prefix = "the path \"drive\" has no prefix and is not absolute on this computer";
    let cases = [
        ("profile:drive", "drive is missing", None),
        ("drive", "jmri-jmrit-roster.directory", Some(no_prefix)),
    ];

    for (roster, problem_text, expected_cause) in cases {
        let settings = format!("jmri-jmrit-roster.directory={roster}");
        let files = MemoryFiles::new(&[(SHARED, &settings)]);
        let found = storage().find_files(&files).unwrap();
        let error = found.roster.unwrap_err();
        let cause = error.source().map(ToString::to_string);

        let expected = files_in("", "");
        assert_eq!(
            [found.locations, found.cars, found.locomotives],
            expected[..3]
        );
        assert!(starts_with(&error, ""));
        assert!(error.to_string().contains(problem_text));
        assert_eq!(cause.as_deref(), expected_cause);
        assert!(cause.is_none_or(|cause| error.to_string().ends_with(&cause)));

        let named = storage().folders(&files);
        assert_eq!(named.cars, Some(in_layout("")));
        assert_eq!(named.dcc.is_none(), expected_cause.is_some());
    }
}
