//! These tests follow links on Windows. If Windows does not let you make links,
//! some of these tests fail at `unwrap`.
#![cfg(windows)]

use std::fs;
use std::os::windows::fs::{symlink_dir, symlink_file};
use std::path::PathBuf;
use std::process::Command;

use dispatchrr_server_shell::layout_access::{AccessError, LayoutAccess};

// A junction is a Windows link that points to a folder. Anyone can make a
// junction, but Windows can ask for extra rights to make a symbolic link. This
// test runs `mklink` because the standard library cannot make junctions.
#[test]
fn a_junction_to_a_folder_on_this_computer_is_followed() {
    let folder = tempfile::tempdir().unwrap();
    let layout = folder.path().join("layout");
    let shelf = folder.path().join("shelf");
    fs::create_dir(&layout).unwrap();
    fs::create_dir(&shelf).unwrap();
    fs::write(shelf.join("cars.txt"), "PHW 10").unwrap();
    let junction = layout.join("junction");
    let mut make_junction = Command::new("cmd");
    make_junction.args(["/C", "mklink", "/J"]);
    let made = make_junction.arg(&junction).arg(&shelf).status().unwrap();
    assert!(made.success());

    let access = LayoutAccess::new(layout, vec![]);
    let contents = access.read(&junction.join("cars.txt")).unwrap();
    assert_eq!(contents.as_deref(), Some(b"PHW 10".as_slice()));
}

// On Windows, a file can hold extra contents under a name such as `cars.txt:a`.
// The file on the shelf has extra contents. The link in the layout has none.
#[test]
fn a_stream_that_a_link_does_not_have_is_not_opened() {
    let folder = tempfile::tempdir().unwrap();
    let layout = folder.path();
    let shelf = layout.join("shelf");
    fs::create_dir(&shelf).unwrap();
    fs::write(shelf.join("cars.txt:a"), "PHW 11").unwrap();
    symlink_file(shelf.join("cars.txt"), layout.join("cars.txt")).unwrap();
    let access = LayoutAccess::new(layout.to_owned(), vec![]);
    assert!(access.read(&layout.join("cars.txt")).unwrap().is_some());
    assert_eq!(access.read(&layout.join("cars.txt:a")).unwrap(), None);
}

// `j::$INDEX_ALLOCATION` is another name for the folder `j`. By itself, it
// looks like a path on drive J, so `join` cannot add it to the layout's folder.
#[test]
fn a_name_that_looks_like_a_drive_does_not_hide_a_link() {
    let folder = tempfile::tempdir().unwrap();
    let layout = folder.path();
    symlink_dir(r"\\server.invalid\share", layout.join("j")).unwrap();
    let access = LayoutAccess::new(layout.to_owned(), vec![]);
    let path = format!(r"{}\j::$INDEX_ALLOCATION\cars.txt", layout.display());
    let error = access.read(&PathBuf::from(path)).unwrap_err();
    assert!(matches!(error, AccessError::NotApproved(_, Some(share))
        if share.to_string() == r"\\server.invalid\share"));
}

#[test]
fn a_name_with_a_forward_slash_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let layout = format!(r"\\?\{}", folder.path().display());
    let access = LayoutAccess::new(PathBuf::from(&layout), vec![]);
    let path = PathBuf::from(format!(r"{layout}\shelf/cars.txt"));
    let error = access.read(&path).unwrap_err();
    assert!(matches!(error, AccessError::Outside(asked) if asked == path));
}
