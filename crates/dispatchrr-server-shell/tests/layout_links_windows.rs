//! These tests follow links on Windows. If Windows does not let you make links,
//! some of these tests fail at `unwrap`.
#![cfg(windows)]

use std::fs;
use std::os::windows::fs::{symlink_dir, symlink_file};
use std::path::{Path, PathBuf};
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
// In this test, `cars.txt` is a link to a file in the `shelf` folder, and that
// file has extra contents. The test asks for the extra contents through the
// link and must get nothing.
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

// `j::$INDEX_ALLOCATION` is another name for the folder `j`. `join` would read
// this name as a path on drive J and drop the layout's folder. The test uses
// `format!` to make the path.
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

// This layout has an ordinary folder named `link`. It also has a link named
// `link ` with a space at the end, and that link leads to a share. The test
// creates the link with a path that starts with `\\?\`, because Windows would
// remove the space from any other path. The test then asks for a file inside
// `link `. The server shell must refuse before Windows connects to the share.
#[test]
fn a_name_that_ends_in_a_space_does_not_hide_a_link() {
    let folder = tempfile::tempdir().unwrap();
    let layout = folder.path();
    fs::create_dir(layout.join("link")).unwrap();
    let exact = format!(r"\\?\{}\link ", layout.display());
    symlink_dir(r"\\server.invalid\share", exact).unwrap();
    let access = LayoutAccess::new(layout.to_owned(), vec![]);
    let file = PathBuf::from(format!(r"{}\link \cars.txt", layout.display()));
    let folder = PathBuf::from(format!(r"{}\link \", layout.display()));

    for error in [
        access.read(&file).unwrap_err(),
        access.list(&folder).unwrap_err(),
    ] {
        let asked = [&file, &folder];
        assert!(matches!(error, AccessError::NotApproved(path, None) if asked.contains(&&path)));
    }
}

// The test looks for a drive letter that this computer does not use. A link to
// that drive must give an error.
#[test]
fn a_link_to_a_drive_that_is_not_there_is_unreadable() {
    let folder = tempfile::tempdir().unwrap();
    let layout = folder.path();
    let unused = ('D'..='Z')
        .map(|letter| format!(r"{letter}:\"))
        .find(|drive| !Path::new(drive).exists());
    let unused = unused.expect("a drive letter that is not used");
    symlink_dir(&unused, layout.join("operations")).unwrap();
    let access = LayoutAccess::new(layout.to_owned(), vec![]);
    let path = layout.join("operations");
    let error = access.list(&path).unwrap_err();
    assert!(matches!(&error, AccessError::Unreadable(asked, _) if *asked == path));
    assert!(error.to_string().contains(&path.display().to_string()));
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
