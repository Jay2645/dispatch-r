//! These tests make small profiles in a temporary folder and look for the
//! layout's files.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::{fs, io};

use dispatchrr_server_shell::layout_folder::{LayoutFolder, LayoutFolderError};
use tempfile::TempDir;

const SHARED: &str = "profile/profile.properties";
const COMPUTER: &str = "profile/computer-1/profile.properties";
const OLDER: &str = "profile.properties";
const INVALID: &str = "key=\\u12";
const NO_SETTINGS: &str = "# A comment\n";

fn layout(files: &[(&str, &str)]) -> io::Result<TempDir> {
    let folder = tempfile::tempdir()?;

    for (name, contents) in files {
        let path = folder.path().join(name);
        fs::create_dir_all(path.parent().unwrap_or(folder.path()))?;
        fs::write(path, contents)?;
    }

    Ok(folder)
}

fn look_in(folder: &Path) -> LayoutFolder {
    LayoutFolder {
        profile: folder.to_owned(),
        computer: Some("computer-1".to_owned()),
        settings: Some(folder.join("settings")),
        home: Some(folder.join("home")),
        program: Some(folder.join("program")),
    }
}

fn find(look: &LayoutFolder) -> Result<[PathBuf; 4], LayoutFolderError> {
    let files = look.find_files()?;
    Ok([
        files.locations,
        files.cars,
        files.locomotives,
        files.roster?,
    ])
}

fn files_in(user_files: &Path, roster_folder: &Path) -> [PathBuf; 4] {
    [
        user_files.join("operations/OperationsLocationRoster.xml"),
        user_files.join("operations/OperationsCarRoster.xml"),
        user_files.join("operations/OperationsEngineRoster.xml"),
        roster_folder.join("roster.xml"),
    ]
}

// Each error message starts with a path, so the user can tell where to look.
fn starts_with(error: &LayoutFolderError, path: &Path) -> bool {
    error.to_string().starts_with(&path.display().to_string())
}

// This test never makes an operations folder. We still expect to get the paths.
#[test]
fn the_shared_settings_say_where_the_files_are() {
    let home_files = Path::new("home").join("files");
    let cases = [
        ("program:trains", Path::new("program").join("trains")),
        ("preference:trains", home_files.join("trains")),
        ("", home_files.clone()),
    ];

    for (roster, roster_folder) in cases {
        let settings = format!(
            "jmri-implementation.user-files=home:files\njmri-jmrit-roster.directory={roster}"
        );
        let folder = layout(&[(SHARED, &settings)]).unwrap();
        let user_files = folder.path().join(&home_files);
        let roster_folder = folder.path().join(roster_folder);
        fs::create_dir_all(&user_files).unwrap();
        fs::create_dir_all(&roster_folder).unwrap();

        let expected = files_in(&user_files, &roster_folder);
        assert_eq!(find(&look_in(folder.path())).unwrap(), expected);
    }
}

#[test]
fn the_named_computers_settings_are_used() {
    let shared = "jmri-implementation.user-files=settings:shared";
    let computer = "jmri-implementation.user-files=settings:own";
    let folder = layout(&[(SHARED, shared), (COMPUTER, computer)]).unwrap();
    let cases = [
        (Some("computer-1"), "own"),
        (Some("computer-2"), "shared"),
        (None, "shared"),
    ];

    for (id, folder_name) in cases {
        let mut look = look_in(folder.path());
        look.computer = id.map(str::to_owned);
        let files = folder.path().join("settings").join(folder_name);
        fs::create_dir_all(&files).unwrap();

        assert_eq!(find(&look).unwrap(), files_in(&files, &files));
    }
}

#[test]
fn an_older_profile_keeps_its_files_in_the_profile_folder() {
    let folder = layout(&[(OLDER, "jmri-implementation.user-files=profile:files")]).unwrap();

    let expected = files_in(folder.path(), folder.path());
    assert_eq!(find(&look_in(folder.path())).unwrap(), expected);
}

#[test]
fn a_folder_with_neither_form_of_settings_is_not_a_profile() {
    let empty = layout(&[]).unwrap();
    let missing_shared = layout(&[(OLDER, ""), (COMPUTER, "")]).unwrap();

    for folder in [empty, missing_shared] {
        let error = look_in(folder.path()).find_files().unwrap_err();

        assert!(matches!(&error, LayoutFolderError::NotAProfile(path) if path == folder.path()));
        assert!(starts_with(&error, folder.path()));
        assert!(error.source().is_none());
    }
}

#[test]
fn a_profile_folder_that_is_not_there_cannot_be_read() {
    let missing = Path::new("missing.jmri");

    let error = look_in(missing).find_files().unwrap_err();

    assert!(starts_with(&error, missing));
    assert!(matches!(error, LayoutFolderError::Unreadable(_, cause)
        if cause.kind() == io::ErrorKind::NotFound));
}

// Reading a folder as a file fails on every system, so each case makes a folder
// where the settings file should be.
#[test]
fn a_settings_file_that_cannot_be_read_is_an_error() {
    let cases = [(SHARED, OLDER), (COMPUTER, SHARED), (OLDER, "notes.txt")];

    for (unreadable, other_file) in cases {
        let folder = layout(&[(other_file, NO_SETTINGS)]).unwrap();
        // The error shows the path with this computer's separators, so the path
        // here needs them too.
        let path: PathBuf = folder.path().join(unreadable).components().collect();
        fs::create_dir_all(&path).unwrap();

        let error = look_in(folder.path()).find_files().unwrap_err();

        assert!(matches!(&error, LayoutFolderError::Unreadable(found, _) if *found == path));
        assert!(starts_with(&error, &path));
        assert!(error.source().unwrap().is::<io::Error>());
    }
}

#[test]
fn an_empty_settings_file_is_an_error() {
    let shared_is_empty = vec![(SHARED, "")];
    let computer_is_empty = vec![(SHARED, NO_SETTINGS), (COMPUTER, "")];

    for (files, empty) in [(shared_is_empty, SHARED), (computer_is_empty, COMPUTER)] {
        let folder = layout(&files).unwrap();
        let path: PathBuf = folder.path().join(empty).components().collect();

        let error = look_in(folder.path()).find_files().unwrap_err();

        assert!(matches!(&error, LayoutFolderError::EmptySettings(found) if *found == path));
        assert!(starts_with(&error, &path));
        assert!(error.source().is_none());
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

    for (files, problem) in cases {
        let folder = layout(&files).unwrap();

        let error = look_in(folder.path()).find_files().unwrap_err();
        let cause = error.source().unwrap().to_string();

        assert!(starts_with(&error, folder.path()));
        assert!(error.to_string().contains(problem));
        assert!(error.to_string().ends_with(&cause));
    }
}

// The second case puts a file named "drive" where the folder should be.
#[test]
fn a_user_files_folder_that_is_missing_or_cannot_be_read_is_an_error() {
    let setting = (SHARED, "jmri-implementation.user-files=profile:drive");

    for files in [vec![setting], vec![setting, ("drive", "")]] {
        let folder = layout(&files).unwrap();
        let drive = folder.path().join("drive");

        let error = look_in(folder.path()).find_files().unwrap_err();

        assert!(matches!(&error, LayoutFolderError::Unreadable(path, _) if *path == drive));
        assert!(starts_with(&error, &drive));
        assert!(error.source().unwrap().is::<io::Error>());
    }
}

#[test]
fn the_operations_files_are_found_without_a_roster_folder() {
    let cases = [
        ("profile:drive", "drive could not be read"),
        ("drive", "jmri-jmrit-roster.directory"),
    ];

    for (roster, problem) in cases {
        let settings = format!("jmri-jmrit-roster.directory={roster}");
        let folder = layout(&[(SHARED, &settings)]).unwrap();

        let files = look_in(folder.path()).find_files().unwrap();
        let error = files.roster.unwrap_err();
        let cause = error.source().unwrap().to_string();

        let expected = files_in(folder.path(), folder.path());
        assert_eq!(
            [files.locations, files.cars, files.locomotives],
            expected[..3]
        );
        assert!(starts_with(&error, folder.path()));
        assert!(error.to_string().contains(problem));
        assert!(error.to_string().ends_with(&cause));
    }
}

// The sample railroad has no profile.properties, so the test writes one that
// points to it.
#[test]
fn the_sample_railroads_files_are_found() {
    let sample = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../model-railroad-records/tests/layouts/sample.jmri");
    let written = sample.to_str().unwrap().replace('\\', "/");
    let settings = format!("jmri-implementation.user-files={written}");
    let folder = layout(&[(SHARED, &settings)]).unwrap();

    for file in find(&look_in(folder.path())).unwrap() {
        assert!(file.is_file(), "{} is missing", file.display());
    }
}
