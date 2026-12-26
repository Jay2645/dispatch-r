//! These tests cover the warning for each place where a data folder can be.

use std::path::Path;

use dispatchrr_server_shell::data_folder::{DataFolderPlace, data_folder_warning};

#[test]
fn a_folder_on_this_computer_gets_no_warning() -> Result<(), Box<dyn std::error::Error>> {
    let folder = tempfile::tempdir()?;
    let place = DataFolderPlace::of(folder.path())?;
    assert_eq!(place, DataFolderPlace::ThisComputer);
    assert_eq!(data_folder_warning(folder.path(), Ok(place)), None);
    Ok(())
}

#[test]
fn a_folder_on_another_computer_gets_a_warning() {
    let folder = Path::new("/mnt/trains");
    let warning = data_folder_warning(folder, Ok(DataFolderPlace::NetworkShare));
    assert_eq!(
        warning.as_deref(),
        Some(
            "Dispatch-R keeps its data in /mnt/trains, and that folder is on a network share. If \
             the connection or the file server fails while Dispatch-R saves, changes can be lost. \
             Close Dispatch-R, and move the folder and the files in it to a disk of this computer. Then start Dispatch-R \
             with the new path. If Dispatch-R runs in a container, change the folder that the \
             container mounts at this path. Anyone who can open the folder can control Dispatch-R. \
             Never run two copies of Dispatch-R with the same data folder."
        )
    );
}

#[test]
fn a_folder_in_an_unknown_place_gets_a_warning() {
    let warning = data_folder_warning(Path::new("/mnt/trains"), Ok(DataFolderPlace::Unknown));
    assert_eq!(
        warning.as_deref(),
        Some(
            "Dispatch-R cannot tell if /mnt/trains is on this computer: the operating \
             system does not show where the files are. If that folder is on another computer, changes can be lost."
        )
    );
}

// If the folder is missing, the server stops when it reads its settings.
#[test]
fn a_missing_folder_gets_a_warning() -> Result<(), Box<dyn std::error::Error>> {
    let missing = tempfile::tempdir()?.path().join("missing");
    let place = DataFolderPlace::of(&missing);
    assert!(place.is_err(), "{place:?}");
    assert!(data_folder_warning(&missing, place).is_some());
    Ok(())
}
