//! These tests follow Unix links in a layout's folder. The tests for Windows
//! are in `layout_links_windows.rs`.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use dispatchrr_server_shell::layout_access::{AccessError, LayoutAccess};
use dispatchrr_server_shell::network_share::NetworkShare;

#[test]
fn a_link_to_a_file_or_folder_on_this_computer_is_followed() {
    let folder = tempfile::tempdir().unwrap();
    let layout = folder.path().join("Club.jmri");
    let shelf = folder.path().join("shelf");
    fs::create_dir(&layout).unwrap();
    fs::create_dir(&shelf).unwrap();
    fs::write(shelf.join("cars.txt"), "PHW 10").unwrap();
    symlink("../shelf", layout.join("relative")).unwrap();
    symlink(&shelf, layout.join("absolute")).unwrap();
    symlink("relative/cars.txt", layout.join("cars.txt")).unwrap();
    symlink("relative", layout.join("again")).unwrap();
    let access = LayoutAccess::new(layout.clone(), vec![]);

    for file in ["relative/cars.txt", "absolute/cars.txt", "cars.txt"] {
        let contents = access.read(&layout.join(file)).unwrap().unwrap();
        assert_eq!(contents, b"PHW 10", "{file}");
    }

    let listed = access.list(&layout.join("relative")).unwrap();
    assert_eq!(listed.unwrap(), [layout.join("relative/cars.txt")]);

    for missing in [
        "relative/gone.txt",
        "again/gone.txt",
        "absolute/gone.txt",
        "shelf/cars.txt",
    ] {
        assert_eq!(access.read(&layout.join(missing)).unwrap(), None);
        assert_eq!(access.list(&layout.join(missing)).unwrap(), None);
    }
}

// The link `through` leads to the file `gone.txt` in the linked folder
// `relative`. That folder is there, but the file `gone.txt` is missing.
#[test]
fn a_link_to_something_that_is_gone_is_unreadable() {
    let folder = tempfile::tempdir().unwrap();
    let layout = folder.path().to_owned();
    fs::create_dir(layout.join("shelf")).unwrap();
    symlink("shelf", layout.join("relative")).unwrap();
    symlink("relative/gone.txt", layout.join("through")).unwrap();
    symlink("gone", layout.join("end.txt")).unwrap();
    symlink("end.txt", layout.join("chain")).unwrap();
    symlink(".", layout.join("outer")).unwrap();
    let access = LayoutAccess::new(layout.clone(), vec![]);
    let broken = [("end.txt", "end.txt"), ("end.txt/cars.txt", "end.txt")];
    let broken = broken
        .into_iter()
        .chain([("chain", "end.txt"), ("outer/end.txt", "end.txt")]);

    for (name, link) in broken.chain([("through", "through"), ("through/cars.txt", "through")]) {
        let path = layout.join(name);
        let named = layout.join(link).display().to_string();

        for error in [access.read(&path).err(), access.list(&path).err()] {
            let error = error.unwrap();
            assert!(matches!(&error, AccessError::Unreadable(asked, _) if *asked == path));
            assert!(error.to_string().contains(&named));
        }
    }
}

// In the layout, `shelf` is a link. The path `shelf/..` leads to the folder
// that holds the real shelf.
#[test]
fn a_link_can_lead_through_a_second_link_and_back_up() {
    let folder = tempfile::tempdir().unwrap();
    let layout = folder.path().join("Club.jmri");
    fs::create_dir(&layout).unwrap();
    fs::create_dir(folder.path().join("shelf")).unwrap();
    fs::write(folder.path().join("shelf/cars.txt"), "PHW 10").unwrap();
    symlink("shelf/cars.txt", folder.path().join("cars.txt")).unwrap();
    symlink("../shelf", layout.join("shelf")).unwrap();
    symlink("shelf/../cars.txt", layout.join("cars.txt")).unwrap();

    let access = LayoutAccess::new(layout.clone(), vec![]);
    let contents = access.read(&layout.join("cars.txt")).unwrap();
    assert_eq!(contents.unwrap(), b"PHW 10");
}

#[test]
fn a_link_to_a_network_folder_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let layout = folder.path().to_owned();
    symlink("//server.invalid/share", layout.join("direct")).unwrap();
    symlink("direct", layout.join("second")).unwrap();
    symlink("//server.invalid/share/cars.txt", layout.join("cars.txt")).unwrap();
    let access = LayoutAccess::new(layout.clone(), vec![]);

    for name in ["direct", "direct/", "second", "cars.txt", "second/cars.txt"] {
        let path = layout.join(name);

        for error in [access.read(&path).err(), access.list(&path).err()] {
            assert!(
                matches!(error.unwrap(), AccessError::NotApproved(asked, Some(share))
                if asked == path && share.to_string() == r"\\server.invalid\share")
            );
        }
    }

    let (server, share) = ("server.invalid".to_owned(), "share".to_owned());
    let access = LayoutAccess::new(layout.clone(), vec![NetworkShare { server, share }]);
    let error = access.read(&layout.join("second/cars.txt")).unwrap_err();
    assert!(matches!(error, AccessError::Unreadable(..)), "{error}");
}

// This test adds a second slash to the start of the temporary folder's path.
// Dispatch-R then reads the path as a network share. Unix ignores the extra
// slash and still opens the folder.
#[test]
fn a_link_on_a_share_to_a_drive_is_not_followed() {
    let folder = tempfile::tempdir().unwrap();
    let real = folder.path().canonicalize().unwrap();
    let layout = PathBuf::from(format!("/{}", real.display()));
    let volume = r"\\?\Volume{b75e2c83-0000-0000-0000-602f00000000}\";
    let access = LayoutAccess::new(layout.clone(), vec![]);
    fs::write(layout.join("cars.txt"), "PHW 10").unwrap();
    symlink("cars.txt", layout.join("relative")).unwrap();
    assert!(access.read(&layout.join("relative")).unwrap().is_some());

    for target in [r"D:\Shelf", volume] {
        let link = layout.join(target);
        symlink(target, &link).unwrap();
        let message = access.read(&link).unwrap_err().to_string();
        let expected = format!(
            "could not be read: a link leads to {target}. That drive may be on another computer"
        );
        assert!(message.ends_with(&expected), "{message}");
    }
}

#[test]
fn a_layout_folder_can_be_a_link_to_a_share() {
    let folder = tempfile::tempdir().unwrap();
    let layout = folder.path().join("Club");
    let first = folder.path().join("first");
    symlink("//server.invalid/share/Club.jmri", &first).unwrap();
    symlink("first", &layout).unwrap();
    let cars = layout.join("cars.txt");
    let access = LayoutAccess::new(layout.clone(), vec![]);

    for error in [access.read(&cars).err(), access.list(&cars).err()] {
        assert!(
            matches!(error.unwrap(), AccessError::NotApproved(asked, Some(share))
            if asked == cars && share.to_string() == r"\\server.invalid\share")
        );
    }

    let (server, share) = ("server.invalid".to_owned(), "share".to_owned());
    let access = LayoutAccess::new(layout, vec![NetworkShare { server, share }]);

    for error in [access.read(&cars).err(), access.list(&cars).err()] {
        assert!(matches!(error.unwrap(), AccessError::Unreadable(..)));
    }
}

#[test]
fn a_link_that_never_ends_cannot_be_read() {
    let folder = tempfile::tempdir().unwrap();
    let link = folder.path().join("cars.txt");
    symlink(&link, &link).unwrap();
    let access = LayoutAccess::new(folder.path().to_owned(), vec![]);
    let error = access.read(&link).unwrap_err();
    assert!(matches!(error, AccessError::Unreadable(path, _) if path == link));
}
