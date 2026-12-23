//! These tests look for the files of small [JMRI](https://www.jmri.org/)
//! profiles. Some profiles are in memory. The others are in a temporary folder.

mod common;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{fs, io};

use common::{LAYOUT, MemoryFiles};
use dispatchrr_equipment::{Answer, EquipmentFolders, LayoutFiles, Reason};
use dispatchrr_jmri_storage::{JmriStorage, JmriStorageError, ProfileFiles};
use tempfile::TempDir;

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

fn found(storage: &JmriStorage, files: &MemoryFiles) -> Result<[PathBuf; 4], Reason> {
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

fn problem(files: &MemoryFiles) -> Option<Reason> {
    storage().find_files(files).err()
}

// Each error message starts with a path, so the user can tell where to look.
fn starts_with(error: &Reason, path: &str) -> bool {
    let path = in_layout(path);
    let path: PathBuf = path.components().collect();
    error.to_string().starts_with(&path.display().to_string())
}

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

    fn read(&self, file: &Path) -> Answer<Vec<u8>> {
        if_present(file, fs::read(file))
    }

    fn list(&self, folder: &Path) -> Answer<Vec<PathBuf>> {
        let entries = if_present(folder, fs::read_dir(folder))?;
        Ok(entries.map(|entries| entries.flatten().map(|entry| entry.path()).collect()))
    }
}

fn if_present<T>(path: &Path, result: io::Result<T>) -> Answer<T> {
    match result {
        Ok(found) => Ok(Some(found)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => {
            let message = format!("{} could not be read: {error}", path.display());
            Err(Arc::new(io::Error::new(error.kind(), message)))
        }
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

fn find_files(folder: &Path) -> Result<ProfileFiles, Reason> {
    look_in(folder).find_files(&OnDisk(folder))
}

fn find(look: &JmriStorage, folder: &Path) -> Result<[PathBuf; 4], Reason> {
    let files = look.find_files(&OnDisk(folder))?;
    Ok([
        files.locations,
        files.cars,
        files.locomotives,
        files.roster?,
    ])
}

fn disk_files_in(user_files: &Path, roster_folder: &Path) -> [PathBuf; 4] {
    [
        user_files.join("operations/OperationsLocationRoster.xml"),
        user_files.join("operations/OperationsCarRoster.xml"),
        user_files.join("operations/OperationsEngineRoster.xml"),
        roster_folder.join("roster.xml"),
    ]
}

fn disk_starts_with(error: &Reason, path: &Path) -> bool {
    error.to_string().starts_with(&path.display().to_string())
}

// The message names the path once.
fn assert_names_unreadable(error: &Reason, path: &Path) {
    assert!(error.is::<io::Error>());
    assert!(disk_starts_with(error, path));
    let shown = path.display().to_string();
    assert_eq!(error.to_string().matches(&shown).count(), 1);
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
        let folder = layout(&files).unwrap();
        // The error shows the path with this computer's separators, so the path
        // here needs them too.
        let path: PathBuf = folder.path().join(empty).components().collect();

        let error = find_files(folder.path()).unwrap_err();

        let empty_file = error.downcast_ref();
        assert!(matches!(empty_file, Some(JmriStorageError::EmptyFile(found)) if *found == path));
        assert!(disk_starts_with(&error, &path));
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

        assert!(disk_starts_with(&error, folder.path()));
        assert!(error.to_string().contains(problem));
        assert!(error.to_string().ends_with(&cause));
    }
}

// The second case puts a file named "drive" where the folder should be.
#[test]
fn a_user_files_folder_that_is_missing_or_cannot_be_read_is_an_error() {
    let setting = (SHARED, "jmri-implementation.user-files=profile:drive");
    let missing = layout(&[setting]).unwrap();
    let file = layout(&[setting, ("drive", "")]).unwrap();

    let error = find_files(missing.path()).unwrap_err();
    let drive = missing.path().join("drive");
    assert!(disk_starts_with(&error, &drive));
    let missing_folder = error.downcast_ref();
    assert!(
        matches!(missing_folder, Some(JmriStorageError::MissingFolder(path)) if *path == drive)
    );
    let drive = file.path().join("drive");
    assert_names_unreadable(&find_files(file.path()).unwrap_err(), &drive);
}

#[test]
fn the_operations_files_are_found_without_a_roster_folder() {
    let cases = [
        ("profile:drive", "drive is missing"),
        ("drive", "jmri-jmrit-roster.directory"),
    ];

    for (roster, problem) in cases {
        let settings = format!("jmri-jmrit-roster.directory={roster}");
        let folder = layout(&[(SHARED, &settings)]).unwrap();

        let files = find_files(folder.path()).unwrap();
        let error = files.roster.unwrap_err();
        let cause = error.source().map(ToString::to_string);

        let expected = disk_files_in(folder.path(), folder.path());
        assert_eq!(
            [files.locations, files.cars, files.locomotives],
            expected[..3]
        );
        assert!(disk_starts_with(&error, folder.path()));
        assert!(error.to_string().contains(problem));
        assert!(cause.is_none_or(|cause| error.to_string().ends_with(&cause)));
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
