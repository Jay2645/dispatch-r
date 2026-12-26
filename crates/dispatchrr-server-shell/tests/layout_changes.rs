//! These tests write and remove files in a made-up layout in a temporary
//! folder. The expected results come from decision record 0007 and from the
//! `FileSteps` trait in the `dispatchrr-layout-save` crate.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::{fs, io};

use dispatchrr_server_shell::layout_access::{AccessError, LayoutAccess};
use tempfile::TempDir;

const CARS: &str = "Club.jmri/operations/cars.xml";

// Makes the layout `Club.jmri` with one file of the home program. Also makes a
// folder named `shelf` beside the layout. That folder has one file in it.
fn made_up_layout() -> io::Result<(TempDir, LayoutAccess)> {
    let folder = tempfile::tempdir()?;
    fs::create_dir_all(folder.path().join("Club.jmri/operations"))?;
    fs::create_dir(folder.path().join("shelf"))?;
    fs::write(folder.path().join(CARS), "PHW 10")?;
    fs::write(folder.path().join("shelf/cars.xml"), "PHW 10")?;
    let access = LayoutAccess::new(folder.path().join("Club.jmri"), vec![]);
    Ok((folder, access))
}

// Tries to write a file at the path and to remove it. Returns the two errors.
fn errors(access: &LayoutAccess, path: &Path) -> [Option<AccessError>; 2] {
    [
        access.write_new(path, b"new").err(),
        access.remove(path).err(),
    ]
}

// Dispatch-R must refuse to write or remove a file at this path.
fn is_refused(access: &LayoutAccess, path: &Path) -> bool {
    let expected = format!(
        "{} was not changed. Dispatch-R changes files only inside the layout's `dispatch-r` folder",
        path.display()
    );

    errors(access, path).iter().all(|error| {
        error.as_ref().is_some_and(|error| {
            matches!(error, AccessError::NotOurs(asked) if asked == path)
                && error.source().is_none()
                && error.to_string() == expected
        })
    })
}

fn is_unwritable(error: &AccessError, path: &Path) -> bool {
    let start = format!("{} could not be changed: ", path.display());
    let has_reason = error.source().is_some_and(<dyn Error>::is::<io::Error>);
    matches!(error, AccessError::Unwritable(asked, _) if asked == path)
        && error.to_string().starts_with(&start)
        && has_reason
}

#[test]
fn a_new_file_is_written_in_full_and_its_missing_folders_are_made() {
    let (_folder, access) = made_up_layout().unwrap();
    let extras = access.layout_folder().join("dispatch-r");

    for (name, contents) in [
        ("backups/operations/cars.xml.1", "PHW 10"),
        ("backups/operations/cars.xml.2", ""),
        ("layout.json", "{}"),
    ] {
        access
            .write_new(&extras.join(name), contents.as_bytes())
            .unwrap();
        assert_eq!(fs::read_to_string(extras.join(name)).unwrap(), contents);
    }
}

#[test]
fn a_name_that_is_in_use_keeps_its_contents() {
    let (_folder, access) = made_up_layout().unwrap();
    let extras = access.layout_folder().join("dispatch-r");
    let file = extras.join("layout.json");
    fs::create_dir_all(extras.join("records")).unwrap();
    fs::write(&file, "old").unwrap();

    let error = access.write_new(&file, b"new").unwrap_err();
    assert!(is_unwritable(&error, &file), "{error}");
    assert_eq!(fs::read_to_string(&file).unwrap(), "old");

    let folder = extras.join("records");
    let error = access.write_new(&folder, b"new").unwrap_err();
    assert!(is_unwritable(&error, &folder), "{error}");
    assert!(folder.is_dir());
}

#[test]
fn removing_a_file_that_is_already_gone_succeeds() {
    let (_folder, access) = made_up_layout().unwrap();
    let extras = access.layout_folder().join("dispatch-r");
    let file = extras.join("saving/note.json");
    access.remove(&file).unwrap();
    assert!(!extras.exists());

    access.write_new(&file, b"note").unwrap();
    access
        .write_new(&extras.join("layout.json"), b"{}")
        .unwrap();

    for _ in 0..2 {
        access.remove(&file).unwrap();
        assert!(!file.exists());
    }

    assert!(extras.join("layout.json").exists());
}

#[test]
fn a_folder_is_not_removed() {
    let (_folder, access) = made_up_layout().unwrap();
    let records = access.layout_folder().join("dispatch-r/records");
    fs::create_dir_all(&records).unwrap();
    let error = access.remove(&records).unwrap_err();
    assert!(is_unwritable(&error, &records), "{error}");
    assert!(records.is_dir());
}

#[test]
fn a_path_outside_the_folder_for_our_own_files_is_refused() {
    let (folder, mut access) = made_up_layout().unwrap();
    fs::create_dir(folder.path().join("Club.jmri/dispatch-r")).unwrap();
    let shelf = folder.path().join("shelf");

    // Dispatch-R may read the files on the shelf. It may not change them.
    access.set_other_folders(vec![shelf.clone()]);
    assert!(access.read(&shelf.join("cars.xml")).unwrap().is_some());

    for path in [
        CARS,
        "Club.jmri/operations/new.xml",
        "Club.jmri/new.xml",
        "Club.jmri/dispatch-r",
        "Club.jmri/dispatch-r/",
        "Club.jmri/dispatch-r2/new.xml",
        "Club.jmri/dispatch-r/../operations/cars.xml",
        "Club.jmri/dispatch-r/../dispatch-r/new.xml",
        "Club.jmri/dispatch-r/.. /operations/cars.xml",
        "Club.jmri/operations/../dispatch-r/new.xml",
        "Club.jmri/operations/dispatch-r/new.xml",
        "shelf/cars.xml",
        "shelf/dispatch-r/new.xml",
        "dispatch-r/new.xml",
    ] {
        let path = folder.path().join(path);
        assert!(is_refused(&access, &path), "{}", path.display());
    }

    assert!(is_refused(&access, Path::new("dispatch-r/new.xml")));
    assert_eq!(fs::read(folder.path().join(CARS)).unwrap(), b"PHW 10");
    assert_eq!(fs::read(shelf.join("cars.xml")).unwrap(), b"PHW 10");
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 2);
    assert_eq!(fs::read_dir(access.layout_folder()).unwrap().count(), 2);
}

// If the layout's drive is not connected, the layout's folder may be missing.
#[test]
fn a_missing_layout_folder_is_an_error_and_is_not_made() {
    let folder = tempfile::tempdir().unwrap();
    let layout = folder.path().join("Club.jmri");
    let access = LayoutAccess::new(layout.clone(), vec![]);
    let file = layout.join("dispatch-r/layout.json");

    for error in errors(&access, &file) {
        let error = error.unwrap();
        assert!(
            error
                .to_string()
                .ends_with("the layout's folder is missing")
        );
        assert!(is_unwritable(&error, &file), "{error}");
    }

    assert!(!layout.exists());
}

#[test]
fn a_layout_on_a_share_needs_no_approval_for_a_change() {
    let layout = PathBuf::from("//server.invalid/share/Club.jmri");
    let access = LayoutAccess::new(layout.clone(), vec![]);

    for error in errors(&access, &layout.join("dispatch-r/layout.json")) {
        let error = error.unwrap();
        assert!(
            matches!(
                error,
                AccessError::Unwritable(..) | AccessError::Unreadable(..)
            ),
            "{error}"
        );
    }
}

#[cfg(unix)]
mod links {
    use std::os::unix::fs::symlink;

    use super::*;

    // The link `inside` leads to a folder that Dispatch-R may change.
    // Dispatch-R must still refuse that link.
    #[test]
    fn a_link_is_never_followed_or_removed() {
        let (folder, access) = made_up_layout().unwrap();
        let extras = access.layout_folder().join("dispatch-r");
        fs::create_dir_all(extras.join("records")).unwrap();
        symlink("../operations", extras.join("operations")).unwrap();
        symlink(folder.path().join("shelf"), extras.join("shelf")).unwrap();
        symlink("../operations/cars.xml", extras.join("cars.xml")).unwrap();
        symlink("../operations/gone.xml", extras.join("gone.xml")).unwrap();
        symlink("records", extras.join("inside")).unwrap();
        symlink("//server.invalid/share", extras.join("share")).unwrap();

        for (path, link) in [
            ("operations/cars.xml", "operations"),
            ("operations/new.xml", "operations"),
            ("operations/new/new.xml", "operations"),
            ("shelf/cars.xml", "shelf"),
            ("cars.xml", "cars.xml"),
            ("gone.xml", "gone.xml"),
            ("inside/new.xml", "inside"),
            ("share/new.xml", "share"),
        ] {
            let path = extras.join(path);

            for error in errors(&access, &path) {
                let error = error.unwrap();
                let expected = format!("{link} is a link");
                assert!(error.to_string().contains(&expected), "{error}");
                assert!(is_unwritable(&error, &path), "{error}");
            }

            assert!(extras.join(link).is_symlink());
        }

        assert_eq!(fs::read(folder.path().join(CARS)).unwrap(), b"PHW 10");
        let operations = access.layout_folder().join("operations");
        assert_eq!(fs::read_dir(operations).unwrap().count(), 1);
        assert_eq!(
            fs::read_dir(folder.path().join("shelf")).unwrap().count(),
            1
        );
    }

    #[test]
    fn the_folder_for_our_own_files_cannot_be_a_link() {
        let (folder, access) = made_up_layout().unwrap();
        let extras = access.layout_folder().join("dispatch-r");
        symlink("operations", &extras).unwrap();

        for error in errors(&access, &extras.join("cars.xml")) {
            let error = error.unwrap();
            assert!(is_unwritable(&error, &extras.join("cars.xml")), "{error}");
        }

        assert_eq!(fs::read(folder.path().join(CARS)).unwrap(), b"PHW 10");
    }

    #[test]
    fn a_layout_that_a_person_opened_through_a_link_can_be_changed() {
        let (folder, _) = made_up_layout().unwrap();
        let link = folder.path().join("My layout");
        symlink("Club.jmri", &link).unwrap();
        let access = LayoutAccess::new(link.clone(), vec![]);
        access
            .write_new(&link.join("dispatch-r/layout.json"), b"{}")
            .unwrap();
        let real = folder.path().join("Club.jmri/dispatch-r/layout.json");
        assert_eq!(fs::read(&real).unwrap(), b"{}");
        access.remove(&link.join("dispatch-r/layout.json")).unwrap();
        assert!(!real.exists());
    }

    #[test]
    fn a_layout_folder_that_leads_to_a_share_needs_approval() {
        let folder = tempfile::tempdir().unwrap();
        let layout = folder.path().join("Club.jmri");
        symlink("//server.invalid/share/Club.jmri", &layout).unwrap();
        let access = LayoutAccess::new(layout.clone(), vec![]);

        for error in errors(&access, &layout.join("dispatch-r/layout.json")) {
            let error = error.unwrap();
            assert!(
                matches!(error, AccessError::NotApproved(_, Some(_))),
                "{error}"
            );
        }
    }

    // Only Windows treats these names in a special way.
    #[test]
    fn a_colon_or_a_dot_at_the_end_is_part_of_the_name() {
        let (_folder, access) = made_up_layout().unwrap();
        let extras = access.layout_folder().join("dispatch-r");

        for name in ["my:panel.xml", "panel."] {
            access.write_new(&extras.join(name), b"panel").unwrap();
            assert_eq!(fs::read(extras.join(name)).unwrap(), b"panel");
        }
    }
}

// Windows removes a dot or a space from the end of a name. If we wrote to the
// name `layout.json:new`, Windows would store the data with the file
// `layout.json`.
#[cfg(windows)]
#[test]
fn a_name_that_windows_reads_in_another_way_is_refused() {
    let (_folder, access) = made_up_layout().unwrap();
    let extras = access.layout_folder().join("dispatch-r");
    fs::create_dir(&extras).unwrap();
    fs::write(extras.join("layout.json"), "old").unwrap();

    for name in [
        "layout.json.",
        "layout.json ",
        "records /cars.json",
        "layout.json:new",
        "layout.json::$DATA",
        "records::$INDEX_ALLOCATION/cars.json",
    ] {
        let path = extras.join(name);

        for error in errors(&access, &path) {
            let error = error.unwrap();
            assert!(is_unwritable(&error, &path), "{error}");
            assert!(
                error
                    .to_string()
                    .ends_with("Windows would use a different name")
            );
        }
    }

    assert_eq!(fs::read(extras.join("layout.json")).unwrap(), b"old");
}

// Anyone can make a junction, a Windows link that points to a folder.
#[cfg(windows)]
#[test]
fn a_junction_is_never_followed() {
    let (folder, access) = made_up_layout().unwrap();
    let extras = access.layout_folder().join("dispatch-r");
    fs::create_dir(&extras).unwrap();
    let junction = extras.join("operations");
    let mut make_junction = std::process::Command::new("cmd");
    make_junction.args(["/C", "mklink", "/J"]).arg(&junction);
    let target = access.layout_folder().join("operations");
    assert!(make_junction.arg(target).status().unwrap().success());

    for name in ["cars.xml", "new.xml"] {
        let path = junction.join(name);

        for error in errors(&access, &path) {
            assert!(is_unwritable(&error.unwrap(), &path), "{name}");
        }
    }

    assert_eq!(fs::read(folder.path().join(CARS)).unwrap(), b"PHW 10");
}
