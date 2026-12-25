//! These tests make small profiles in a temporary folder and look for the
//! layout's files.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{fmt, fs, io};

use dispatchrr_equipment::{LayoutFiles, ReadError, ReadResult};
use dispatchrr_jmri_storage::{JmriStorage, JmriStorageError, ProfileFiles};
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

// Opens files in a temporary folder. If a file cannot be read, the error
// message has the file's path in it.
struct OnDisk<'a>(&'a Path);

impl LayoutFiles for OnDisk<'_> {
    fn layout_folder(&self) -> &Path {
        self.0
    }

    fn read(&self, file: &Path) -> ReadResult<Vec<u8>> {
        if_present(file, fs::read(file))
    }

    fn list(&self, folder: &Path) -> ReadResult<Vec<PathBuf>> {
        let entries = if_present(folder, fs::read_dir(folder))?;
        Ok(entries.map(|entries| entries.flatten().map(|entry| entry.path()).collect()))
    }
}

fn if_present<T>(path: &Path, result: io::Result<T>) -> ReadResult<T> {
    match result {
        Ok(found) => Ok(Some(found)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(Arc::new(CannotRead(path.to_owned(), error))),
    }
}

// If the server cannot read a file, it returns an error with the file's path in
// the message. These tests return a similar error. `source` returns the error
// from the operating system.
#[derive(Debug)]
struct CannotRead(PathBuf, io::Error);

impl fmt::Display for CannotRead {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} could not be read: {}", self.0.display(), self.1)
    }
}

impl Error for CannotRead {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.1)
    }
}

fn look_in(folder: &Path) -> JmriStorage {
    JmriStorage {
        computer: Some("computer-1".to_owned()),
        settings: Some(folder.join("settings")),
        home: Some(folder.join("home")),
        program: Some(folder.join("program")),
    }
}

fn find_files(folder: &Path) -> Result<ProfileFiles, ReadError> {
    look_in(folder).find_files(&OnDisk(folder))
}

fn find(look: &JmriStorage, folder: &Path) -> Result<[PathBuf; 4], ReadError> {
    let files = look.find_files(&OnDisk(folder))?;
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
fn starts_with(error: &ReadError, path: &Path) -> bool {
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
        assert_eq!(
            find(&look_in(folder.path()), folder.path()).unwrap(),
            expected
        );
        let named = look_in(folder.path()).folders(&OnDisk(folder.path()));
        let user_files = Some(user_files);
        let expected = [user_files.clone(), user_files.clone(), user_files];
        assert_eq!([named.places, named.cars, named.locomotives], expected);
        assert_eq!(named.dcc, Some(roster_folder));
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

        assert_eq!(
            find(&look, folder.path()).unwrap(),
            files_in(&files, &files)
        );
    }
}

#[test]
fn an_older_profile_keeps_its_files_in_the_profile_folder() {
    let folder = layout(&[(OLDER, "jmri-implementation.user-files=profile:files")]).unwrap();

    let expected = files_in(folder.path(), folder.path());
    assert_eq!(
        find(&look_in(folder.path()), folder.path()).unwrap(),
        expected
    );
}

#[test]
fn a_folder_with_neither_form_of_settings_is_not_a_profile() {
    let empty = layout(&[]).unwrap();
    let missing_shared = layout(&[(OLDER, ""), (COMPUTER, "")]).unwrap();

    for folder in [empty, missing_shared] {
        let error = find_files(folder.path()).unwrap_err();

        let not_a_profile = error.downcast_ref();
        assert!(
            matches!(not_a_profile, Some(JmriStorageError::NotAProfile(path)) if path == folder.path())
        );
        assert!(starts_with(&error, folder.path()));
        assert!(error.source().is_none());
    }
}

// The error must show the path only once.
fn assert_names_unreadable(error: &ReadError, path: &Path) {
    assert!(error.is::<CannotRead>());
    assert!(error.source().is_some_and(<dyn Error>::is::<io::Error>));
    assert!(starts_with(error, path));
    let shown = path.display().to_string();
    assert_eq!(error.to_string().matches(&shown).count(), 1);
}

#[test]
fn a_profile_folder_that_is_not_there_cannot_be_read() {
    let missing = Path::new("missing.jmri");

    let error = find_files(missing).unwrap_err();

    assert!(starts_with(&error, missing));
    let missing_folder = error.downcast_ref();
    assert!(
        matches!(missing_folder, Some(JmriStorageError::MissingFolder(path)) if path == missing)
    );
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

        let error = find_files(folder.path()).unwrap_err();

        assert_names_unreadable(&error, &path);
    }
}

#[test]
fn an_empty_settings_file_is_an_error() {
    let shared_is_empty = vec![(SHARED, "")];
    let computer_is_empty = vec![(SHARED, NO_SETTINGS), (COMPUTER, "")];

    for (files, empty) in [(shared_is_empty, SHARED), (computer_is_empty, COMPUTER)] {
        let folder = layout(&files).unwrap();
        // The error shows the path with this computer's separators, so the path
        // here needs them too.
        let path: PathBuf = folder.path().join(empty).components().collect();

        let error = find_files(folder.path()).unwrap_err();

        let empty_file = error.downcast_ref();
        assert!(matches!(empty_file, Some(JmriStorageError::EmptyFile(found)) if *found == path));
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

        let error = find_files(folder.path()).unwrap_err();
        let cause = error.source().unwrap().to_string();

        assert!(starts_with(&error, folder.path()));
        assert!(error.to_string().contains(problem));
        assert!(error.to_string().ends_with(&cause));
    }
}

const USER_FILES_ON_DRIVE: (&str, &str) = (SHARED, "jmri-implementation.user-files=profile:drive");

#[test]
fn a_user_files_folder_that_is_missing_is_an_error() {
    let folder = layout(&[USER_FILES_ON_DRIVE]).unwrap();
    let drive = folder.path().join("drive");
    let error = find_files(folder.path()).unwrap_err();
    assert!(starts_with(&error, &drive));
    let missing_folder = error.downcast_ref();
    assert!(
        matches!(missing_folder, Some(JmriStorageError::MissingFolder(path)) if *path == drive)
    );
}

// The settings give a path for the user-files folder. This test puts a file at
// that path.
#[test]
fn a_user_files_folder_that_cannot_be_read_is_an_error() {
    let folder = layout(&[USER_FILES_ON_DRIVE, ("drive", "")]).unwrap();
    let error = find_files(folder.path()).unwrap_err();
    assert_names_unreadable(&error, &folder.path().join("drive"));
}

#[test]
fn the_operations_files_are_found_without_a_roster_folder() {
    let no_prefix = "the path \"drive\" has no prefix and is not absolute on this computer";
    let cases = [
        ("profile:drive", "drive is missing", None),
        ("drive", "jmri-jmrit-roster.directory", Some(no_prefix)),
    ];

    for (roster, problem, expected_cause) in cases {
        let settings = format!("jmri-jmrit-roster.directory={roster}");
        let folder = layout(&[(SHARED, &settings)]).unwrap();

        let files = find_files(folder.path()).unwrap();
        let error = files.roster.unwrap_err();
        let cause = error.source().map(ToString::to_string);

        let expected = files_in(folder.path(), folder.path());
        assert_eq!(
            [files.locations, files.cars, files.locomotives],
            expected[..3]
        );
        assert!(starts_with(&error, folder.path()));
        assert!(error.to_string().contains(problem));
        assert_eq!(cause.as_deref(), expected_cause);
        assert!(cause.is_none_or(|cause| error.to_string().ends_with(&cause)));

        let named = look_in(folder.path()).folders(&OnDisk(folder.path()));
        assert_eq!(named.cars.as_deref(), Some(folder.path()));
        assert_eq!(named.dcc.is_none(), expected_cause.is_some());
    }
}

// The sample railroad has no profile.properties, so the test writes one that
// points to it.
#[test]
fn the_sample_railroads_files_are_found() {
    let sample =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../jmri-records/tests/layouts/sample.jmri");
    let written = sample.to_str().unwrap().replace('\\', "/");
    let settings = format!("jmri-implementation.user-files={written}");
    let folder = layout(&[(SHARED, &settings)]).unwrap();

    for file in find(&look_in(folder.path()), folder.path()).unwrap() {
        assert!(file.is_file(), "{} is missing", file.display());
    }
}
