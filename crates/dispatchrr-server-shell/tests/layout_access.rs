//! These tests open files in a temporary folder. The network folders are made
//! up, so no test needs a network.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::{fs, io};

use dispatchrr_server_shell::layout_access::{AccessError, LayoutAccess};
use dispatchrr_server_shell::network_share::NetworkShare;

fn share() -> NetworkShare {
    NetworkShare {
        server: "server.invalid".to_owned(),
        share: "share".to_owned(),
    }
}

// Dispatch-R must refuse to read the path and refuse to list it. Returns the
// message that Dispatch-R gives when it refuses to read the path.
fn refused(access: &LayoutAccess, path: &Path) -> Option<String> {
    let read = access.read(path).err()?;
    let listed = access.list(path).err()?;
    let is_refused =
        |error: &AccessError| matches!(error, AccessError::NotApproved(asked, _) if asked == path);
    (is_refused(&read) && is_refused(&listed) && read.source().is_none()).then(|| read.to_string())
}

fn is_allowed(access: &LayoutAccess, path: &Path) -> bool {
    let is_allowed = |error| matches!(error, None | Some(AccessError::Unreadable(..)));
    is_allowed(access.read(path).err()) && is_allowed(access.list(path).err())
}

#[test]
fn a_file_gives_its_contents_even_if_it_is_empty() {
    let folder = tempfile::tempdir().unwrap();
    let access = LayoutAccess::new(folder.path().to_owned(), vec![]);
    let file = folder.path().join("cars.txt");
    assert_eq!(access.read(&file).unwrap(), None);

    for contents in ["", "PHW 10"] {
        fs::write(&file, contents).unwrap();
        assert_eq!(access.read(&file).unwrap().unwrap(), contents.as_bytes());
    }

    assert_eq!(access.layout_folder(), folder.path());
}

// Only Windows removes dots and spaces from the end of a name.
#[cfg(unix)]
#[test]
fn a_name_that_ends_in_a_dot_or_a_space_is_read_where_the_system_keeps_it() {
    let folder = tempfile::tempdir().unwrap();
    let access = LayoutAccess::new(folder.path().to_owned(), vec![]);
    fs::create_dir(folder.path().join("folder ")).unwrap();

    for name in ["folder /cars.", "folder /cars.txt "] {
        fs::write(folder.path().join(name), "PHW 10").unwrap();
        let contents = access.read(&folder.path().join(name)).unwrap();
        assert_eq!(contents.unwrap(), b"PHW 10", "{name}");
    }
}

#[test]
fn a_folder_gives_the_paths_of_its_entries() {
    let folder = tempfile::tempdir().unwrap();
    let access = LayoutAccess::new(folder.path().to_owned(), vec![]);
    fs::create_dir(folder.path().join("cars")).unwrap();
    fs::write(folder.path().join("cars/10.txt"), "").unwrap();
    fs::write(folder.path().join("notes.txt"), "").unwrap();

    let mut entries = access.list(folder.path()).unwrap().unwrap();
    entries.sort();
    let expected = ["cars", "notes.txt"].map(|name| folder.path().join(name));
    assert_eq!(entries, expected);
    assert_eq!(access.list(&folder.path().join("missing")).unwrap(), None);
}

// This test reads a folder as if it were a file, and lists a file as if it were
// a folder. Both give an error on every system.
#[test]
fn a_path_that_cannot_be_read_gives_the_reason() {
    let folder = tempfile::tempdir().unwrap();
    let access = LayoutAccess::new(folder.path().to_owned(), vec![]);
    let file = folder.path().join("cars.txt");
    fs::write(&file, "").unwrap();

    let errors = [
        (folder.path(), access.read(folder.path()).unwrap_err()),
        (file.as_path(), access.list(&file).unwrap_err()),
    ];

    for (path, error) in errors {
        assert!(error.to_string().starts_with(&path.display().to_string()));
        assert!(error.source().unwrap().is::<io::Error>());
        assert!(matches!(error, AccessError::Unreadable(found, _) if found == path));
    }
}

#[test]
fn a_file_outside_the_layouts_folders_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let layout = folder.path().join("Club.jmri");
    let shelf = folder.path().join("shelf");
    let mut access = LayoutAccess::new(layout.clone(), vec![]);
    fs::create_dir(&layout).unwrap();
    fs::create_dir(&shelf).unwrap();
    fs::write(shelf.join("cars.txt"), "PHW 10").unwrap();
    let is_refused = |access: &LayoutAccess, path: &Path| {
        let read = matches!(access.read(path), Err(AccessError::Outside(_)));
        let listed = matches!(access.list(path), Err(AccessError::Outside(_)));
        assert_eq!(read, listed);
        read
    };

    assert!(is_refused(&access, folder.path()));
    assert!(is_refused(&access, &shelf.join("cars.txt")));
    assert!(is_refused(&access, &layout.join("../shelf/cars.txt")));
    assert!(is_refused(&access, &folder.path().join("Club.jmri2")));

    // Windows drops a dot or space at the end of a name.
    for dots in [".. ", "...", ". ", " "] {
        assert!(is_refused(&access, &layout.join(dots).join("cars.txt")));
    }

    // A layout can use a folder with `..` in its path.
    let named = layout.join("../shelf");
    access.set_other_folders(vec![named.clone()]);
    assert!(access.read(&named.join("cars.txt")).unwrap().is_some());
    assert!(is_refused(&access, &named.join("../shelf/cars.txt")));

    access.set_other_folders(vec![]);
    assert!(is_refused(&access, &named.join("cars.txt")));
}

#[test]
fn a_network_folder_is_refused_until_a_person_approves_it() {
    let folder = tempfile::tempdir().unwrap();
    let layout = folder.path().to_owned();
    let paths = [
        "//server.invalid/share",
        r"\\server.invalid\share",
        r"\\?\UNC\server.invalid\share",
    ];

    for path in paths.map(PathBuf::from) {
        let mut access = LayoutAccess::new(layout.clone(), vec![]);
        access.set_other_folders(vec![path.clone()]);
        let expected = r"the network folder \\server.invalid\share has not been approved";
        assert!(refused(&access, &path).unwrap().ends_with(expected));

        // We only check that Dispatch-R tries to open this made-up share.
        let mut access = LayoutAccess::new(layout.clone(), vec![share()]);
        access.set_other_folders(vec![path.clone()]);
        assert!(is_allowed(&access, &path));
    }

    let unknown = PathBuf::from("//?/GLOBALROOT/Device");
    let mut access = LayoutAccess::new(layout, vec![share()]);
    access.set_other_folders(vec![unknown.clone()]);
    let message = refused(&access, &unknown).unwrap();
    assert!(message.ends_with("cannot tell which network share it leads to"));
}

#[test]
fn the_layouts_own_share_needs_no_approval() {
    let layout = PathBuf::from("//server.invalid/share/Club.jmri");
    let mut access = LayoutAccess::new(layout.clone(), vec![]);
    let beside = PathBuf::from("//Server.invalid/share/shelf");
    let other = PathBuf::from("//server.invalid/other");
    access.set_other_folders(vec![beside.clone(), other.clone()]);

    for path in [layout.join("cars.txt"), beside] {
        assert!(is_allowed(&access, &path));
    }

    assert!(refused(&access, &other).is_some());
}

#[test]
fn approving_a_share_with_dots_in_its_name_allows_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let approved = NetworkShare {
        share: "..".to_owned(),
        ..share()
    };
    let mut access = LayoutAccess::new(folder.path().to_owned(), vec![approved]);
    let paths = ["//server.invalid/share", "//server.invalid/../share"].map(PathBuf::from);
    access.set_other_folders(paths.to_vec());
    let messages = [
        "//server.invalid/share: the network folder \\\\server.invalid\\share has not been approved",
        "//server.invalid/../share was not opened because we cannot tell which network share it leads to",
    ];

    for (path, message) in paths.iter().zip(messages) {
        assert_eq!(refused(&access, path), Some(message.to_owned()));
    }
}

#[test]
fn a_layout_folder_with_dots_allows_only_its_own_share() {
    let layout = PathBuf::from("//server.invalid/share/Club.jmri/../../other");
    let mut access = LayoutAccess::new(layout.clone(), vec![]);
    let other = PathBuf::from("//server.invalid/other");
    access.set_other_folders(vec![other.clone()]);
    assert!(is_allowed(&access, &layout.join("cars.txt")));
    assert!(refused(&access, &other).is_some());
}
