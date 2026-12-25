//! Each test reads files in a real folder. Then it changes the folder the way
//! another program could. Last, it runs the check. The expected results come
//! from sections 2 and 3 of
//! `docs/architecture/0007-saving-changes-to-a-layout.md`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::{fs, io};

use dispatchrr_layout_save::{CheckFailure, FileFingerprint, UsedPath, check_unchanged};
use tempfile::TempDir;

fn read(file: &Path) -> io::Result<Option<Vec<u8>>> {
    if_present(fs::read(file))
}

fn list(folder: &Path) -> io::Result<Option<Vec<PathBuf>>> {
    let Some(entries) = if_present(fs::read_dir(folder))? else {
        return Ok(None);
    };

    let paths: io::Result<_> = entries.map(|entry| Ok(entry?.path())).collect();
    paths.map(Some)
}

fn if_present<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        other => other.map(Some),
    }
}

fn check(used: &[UsedPath]) -> Result<(), CheckFailure<io::Error>> {
    check_unchanged(used, read, list)
}

/// A layout with a file of cars, a file of locomotives, and an empty folder.
fn layout() -> io::Result<TempDir> {
    let folder = tempfile::tempdir()?;
    fs::write(folder.path().join("cars.xml"), "a boxcar")?;
    fs::write(folder.path().join("engines.xml"), "a switcher")?;
    fs::create_dir(folder.path().join("backups"))?;
    Ok(folder)
}

fn used_file(path: &Path) -> io::Result<UsedPath> {
    let fingerprint = read(path)?.as_deref().map(FileFingerprint::of);
    Ok(UsedPath::File(path.to_owned(), fingerprint))
}

fn used_folder(path: &Path) -> io::Result<UsedPath> {
    let paths = list(path)?.map(BTreeSet::from_iter);
    Ok(UsedPath::Folder(path.to_owned(), paths))
}

#[test]
fn the_check_passes_if_nothing_changed() {
    let layout = layout().unwrap();
    let used = [
        used_file(&layout.path().join("cars.xml")).unwrap(),
        used_file(&layout.path().join("missing.xml")).unwrap(),
        used_folder(layout.path()).unwrap(),
        used_folder(&layout.path().join("missing")).unwrap(),
    ];

    check(&used).unwrap();
}

#[test]
fn the_check_passes_if_a_file_was_saved_again_with_the_same_contents() {
    let layout = layout().unwrap();
    let cars = layout.path().join("cars.xml");
    let used = [used_file(&cars).unwrap()];

    fs::remove_file(&cars).unwrap();
    fs::write(&cars, "a boxcar").unwrap();

    check(&used).unwrap();
}

#[test]
fn every_file_with_other_contents_has_changed() {
    let layout = layout().unwrap();
    let cars = layout.path().join("cars.xml");
    let engines = layout.path().join("engines.xml");
    let used = [used_file(&cars).unwrap(), used_file(&engines).unwrap()];

    fs::write(&cars, "a tank car").unwrap();
    fs::write(&engines, "a road unit").unwrap();

    let failure = check(&used).unwrap_err();
    assert_eq!(failure.changed, [cars, engines]);
    assert!(failure.unreadable.is_empty());
}

#[test]
fn a_removed_file_has_changed() {
    let layout = layout().unwrap();
    let cars = layout.path().join("cars.xml");
    let used = [used_file(&cars).unwrap()];

    fs::remove_file(&cars).unwrap();

    assert_eq!(check(&used).unwrap_err().changed, [cars]);
}

#[test]
fn a_new_file_has_changed_even_if_it_is_empty() {
    let layout = layout().unwrap();
    let trains = layout.path().join("trains.xml");
    let used = [used_file(&trains).unwrap()];

    fs::write(&trains, "").unwrap();

    assert_eq!(check(&used).unwrap_err().changed, [trains]);
}

#[test]
fn a_folder_has_changed_if_a_name_was_added() {
    let layout = layout().unwrap();
    let used = [used_folder(layout.path()).unwrap()];

    fs::write(layout.path().join("trains.xml"), "a local").unwrap();

    assert_eq!(check(&used).unwrap_err().changed, [layout.path()]);
}

#[test]
fn a_folder_has_changed_if_a_name_was_removed() {
    let layout = layout().unwrap();
    let used = [used_folder(layout.path()).unwrap()];

    fs::remove_file(layout.path().join("cars.xml")).unwrap();

    assert_eq!(check(&used).unwrap_err().changed, [layout.path()]);
}

#[test]
fn a_temporary_name_of_dispatch_r_does_not_change_a_folder() -> io::Result<()> {
    let dir = layout()?;
    let spare = dir.path().join("cars.xml.2222222222222.dispatch-r-new");
    let kept = dir.path().join("cars.xml.2222222222222.dispatch-r-old");
    fs::write(&spare, "new cars")?;
    let used = [used_folder(dir.path())?];

    fs::remove_file(&spare)?;
    fs::write(&kept, "old cars")?;

    check(&used).unwrap();

    fs::write(dir.path().join("trains.xml"), "a local")?;

    assert_eq!(check(&used).unwrap_err().changed, [dir.path()]);
    Ok(())
}

#[test]
fn a_folder_is_the_same_if_only_a_file_in_it_has_other_contents() {
    let layout = layout().unwrap();
    let used = [used_folder(layout.path()).unwrap()];

    fs::write(layout.path().join("cars.xml"), "a tank car").unwrap();

    check(&used).unwrap();
}

#[test]
fn a_new_folder_has_changed_even_if_it_is_empty() {
    let layout = layout().unwrap();
    let photos = layout.path().join("photos");
    let used = [used_folder(&photos).unwrap()];

    fs::create_dir(&photos).unwrap();

    assert_eq!(check(&used).unwrap_err().changed, [photos]);
}

#[test]
fn a_removed_empty_folder_has_changed() {
    let layout = layout().unwrap();
    let backups = layout.path().join("backups");
    let used = [used_folder(&backups).unwrap()];

    fs::remove_dir(&backups).unwrap();

    assert_eq!(check(&used).unwrap_err().changed, [backups]);
}

#[test]
fn an_unreadable_file_does_not_hide_a_changed_one() {
    let layout = layout().unwrap();
    let cars = layout.path().join("cars.xml");
    let engines = layout.path().join("engines.xml");
    let used = [used_file(&cars).unwrap(), used_file(&engines).unwrap()];

    // Reading a folder as a file always fails.
    fs::remove_file(&cars).unwrap();
    fs::create_dir(&cars).unwrap();
    fs::write(&engines, "a road unit").unwrap();

    let failure = check(&used).unwrap_err();
    assert_eq!(failure.changed, [engines]);
    assert_eq!(failure.unreadable.len(), 1);
    assert_eq!(failure.unreadable[0].0, cars);
}

#[test]
fn an_unreadable_folder_does_not_hide_a_changed_file() {
    let layout = layout().unwrap();
    let backups = layout.path().join("backups");
    let cars = layout.path().join("cars.xml");
    let used = [used_folder(&backups).unwrap(), used_file(&cars).unwrap()];

    // Listing a file as a folder always fails.
    fs::remove_dir(&backups).unwrap();
    fs::write(&backups, "a file").unwrap();
    fs::write(&cars, "a tank car").unwrap();

    let failure = check(&used).unwrap_err();
    assert_eq!(failure.changed, [cars]);
    assert_eq!(failure.unreadable.len(), 1);
    assert_eq!(failure.unreadable[0].0, backups);
}

#[test]
fn the_check_fails_if_nothing_changed_but_a_file_cannot_be_read() {
    let layout = layout().unwrap();
    let cars = layout.path().join("cars.xml");
    let used = [used_file(&cars).unwrap()];

    fs::remove_file(&cars).unwrap();
    fs::create_dir(&cars).unwrap();

    let failure = check(&used).unwrap_err();
    assert_eq!(failure.changed, Vec::<PathBuf>::new());
    assert_eq!(failure.unreadable[0].0, cars);
}
