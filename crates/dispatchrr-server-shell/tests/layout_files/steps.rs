//! Each test runs a few steps of a save by themselves. The expected results
//! come from the documentation of `FileSteps`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use dispatchrr_layout_save::FileSteps;
use dispatchrr_server_shell::layout_access::{AccessError, LayoutAccess};
use dispatchrr_server_shell::layout_files::LayoutFiles;

use crate::layout::{CARS, LOG, NOTES, PLACES, ROSTER, contents, files_of, layout};

#[test]
fn a_relative_path_starts_at_the_layouts_folder() {
    let folder = layout();
    let files = files_of(&folder);
    let read = files.read(Path::new(CARS)).unwrap();
    assert_eq!(read.as_deref(), Some(b"old cars".as_slice()));

    let listed = files.list(Path::new("dispatch-r/records")).unwrap();
    let listed: BTreeSet<_> = listed.unwrap().into_iter().collect();
    assert_eq!(listed, BTreeSet::from([CARS.into(), NOTES.into()]));
    assert_eq!(files.list(Path::new("dispatch-r/waiting")).unwrap(), None);
}

#[test]
fn a_swap_gives_each_file_the_name_of_the_other() {
    let folder = layout();
    let files = files_of(&folder);
    let is_swapped = files.exchange(Path::new(CARS), Path::new(LOG)).unwrap();
    assert_eq!(is_swapped, cfg!(unix));
    let found = contents(folder.path());
    let swapped = ("old log", "old cars");
    let unchanged = ("old cars", "old log");
    let (cars, log) = if is_swapped { swapped } else { unchanged };
    assert_eq!(found[Path::new(CARS)], cars);
    assert_eq!(found[Path::new(LOG)], log);
}

#[cfg(unix)]
#[test]
fn a_swap_with_a_missing_file_is_an_error() {
    let folder = layout();
    let before = contents(folder.path());
    let result = files_of(&folder).exchange(Path::new(CARS), Path::new(PLACES));
    assert!(matches!(result, Err(AccessError::Unwritable(..))));
    assert_eq!(contents(folder.path()), before);
}

#[test]
fn a_move_to_a_name_that_is_in_use_leaves_both_files_alone() {
    let folder = layout();
    let files = files_of(&folder);
    let before = contents(folder.path());
    let (cars, log) = (Path::new(CARS), Path::new(LOG));

    for result in [
        files.move_aside(cars, log),
        files.put_at_free_name(cars, log),
    ] {
        let Err(AccessError::Unwritable(_, error)) = result else {
            panic!("the move has to fail: {result:?}");
        };

        assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
    }

    assert_eq!(contents(folder.path()), before);
}

#[test]
fn a_move_takes_the_old_name_away() {
    let folder = layout();
    let files = files_of(&folder);
    let aside = Path::new("dispatch-r/records/cars.json.aside");
    let mut expected = contents(folder.path());

    files.move_aside(Path::new(CARS), aside).unwrap();
    let cars = expected.remove(Path::new(CARS)).unwrap();
    expected.insert(aside.to_owned(), cars);
    assert_eq!(contents(folder.path()), expected);

    files.put_at_free_name(aside, Path::new(CARS)).unwrap();
    let cars = expected.remove(aside).unwrap();
    expected.insert(CARS.into(), cars);
    assert_eq!(contents(folder.path()), expected);
}

#[test]
fn a_file_is_written_again_only_if_it_is_there() {
    let folder = layout();
    let files = files_of(&folder);
    let cars = Path::new(CARS);
    let before = files.read(cars).unwrap().unwrap();
    let other = vec![b'x'; before.len()];
    files.write_again(cars, &other).unwrap();
    assert_eq!(files.read(cars).unwrap(), Some(other));

    let missing = Path::new(PLACES);
    let result = files.write_again(missing, b"places");
    assert!(matches!(result, Err(AccessError::Unwritable(..))));
    assert_eq!(files.read(missing).unwrap(), None);
}

#[test]
fn a_flush_works_even_if_the_folder_is_missing() {
    let folder = layout();
    let files = files_of(&folder);
    files.flush_folder_of(Path::new(CARS)).unwrap();
    let missing = Path::new("dispatch-r/waiting/cars.json");
    files.flush_folder_of(missing).unwrap();
}

// Windows normally limits a path to 260 characters. See
// https://learn.microsoft.com/windows/win32/fileio/maximum-file-path-limitation
// for the limit.
#[test]
fn a_file_with_a_very_long_path_can_be_moved() {
    let folder = tempfile::tempdir().unwrap();
    let layout = folder.path().join("a".repeat(140)).join("b".repeat(140));
    fs::create_dir_all(&layout).unwrap();
    let files = LayoutFiles::new(LayoutAccess::new(layout, Vec::new()));
    let new_file = Path::new("dispatch-r/records/cars.json.new");

    files.write_new(new_file, b"new cars").unwrap();
    files.put_at_free_name(new_file, Path::new(CARS)).unwrap();
    let cars = files.read(Path::new(CARS)).unwrap();
    assert_eq!(cars.as_deref(), Some(b"new cars".as_slice()));
    assert_eq!(files.read(new_file).unwrap(), None);
}

#[test]
fn no_step_changes_a_file_of_the_home_program() {
    let folder = layout();
    let files = files_of(&folder);
    let before = contents(folder.path());
    let (cars, roster) = (Path::new(CARS), Path::new(ROSTER));
    let free = Path::new("cars.json");

    for result in [
        files.exchange(cars, roster).map(drop),
        files.exchange(roster, cars).map(drop),
        files.move_aside(roster, Path::new(PLACES)),
        files.move_aside(cars, free),
        files.put_at_free_name(cars, free),
        files.write_new(free, b"new"),
        files.remove(roster),
        files.write_again(roster, b"roster"),
        files.flush_folder_of(roster),
    ] {
        assert!(matches!(result, Err(AccessError::NotOurs(_))), "{result:?}");
    }

    assert_eq!(contents(folder.path()), before);
}

// `FileSteps` asks for a wait of about half a second.
#[test]
fn a_wait_takes_about_half_a_second() {
    let folder = layout();
    let start = Instant::now();
    files_of(&folder).wait();
    assert!(start.elapsed() >= Duration::from_millis(400));
}
