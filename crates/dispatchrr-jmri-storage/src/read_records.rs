//! Reads the records of a [JMRI](https://www.jmri.org/) profile. While JMRI is
//! saving a file, the file can be missing, empty, or cut short.
//!
//! See "While JMRI is saving" in `docs/reference/jmri-inventory-files.md`.

use std::path::Path;

use dispatchrr_equipment::{
    EquipmentFolders, EquipmentResults, EquipmentStorage, LayoutFiles, ReadError, ReadResult,
};
use jmri_records::{RecordFileError, read_cars, read_locations, read_locomotives, read_roster};

use crate::profile_files::{check_folder, read_nonempty};
use crate::{JmriStorage, JmriStorageError, car_records, dcc_records, locomotive_records, places};

impl EquipmentStorage for JmriStorage {
    fn folders(&self, files: &dyn LayoutFiles) -> EquipmentFolders {
        self.profile_folders(files)
    }

    fn read(&self, files: &dyn LayoutFiles) -> EquipmentResults {
        let found = match self.find_folders(files) {
            Ok(found) => found,
            Err(reason) => {
                return EquipmentResults {
                    places: Err(reason.clone()),
                    cars: Err(reason.clone()),
                    locomotives: Err(reason.clone()),
                    dcc: Err(reason),
                };
            }
        };

        // The roster can be in another folder. Read it even if the user-files
        // folder cannot be read.
        let user_files_check = check_folder(files, &found.user_files);
        let found = Self::name_files(files, found);

        // Read the locations after the cars and locomotives. Someone can add a
        // location and move a car there while we are reading.
        let cars = user_files_check
            .clone()
            .and_then(|()| read_file(files, &found.cars, read_cars));
        let locomotives = user_files_check
            .clone()
            .and_then(|()| read_file(files, &found.locomotives, read_locomotives));
        let locations =
            user_files_check.and_then(|()| read_file(files, &found.locations, read_locations));
        let roster = found.roster;
        let roster = roster.and_then(|roster| read_file(files, &roster, read_roster));

        // If the locations file is missing or cannot be read, each car and
        // locomotive keeps the place that JMRI saved for it.
        let known_locations = locations.as_ref().ok().and_then(Option::as_deref);
        EquipmentResults {
            cars: map_records(cars, |cars| car_records(&cars.entries, known_locations)),
            locomotives: map_records(locomotives, |locomotives| {
                locomotive_records(&locomotives.entries, known_locations)
            }),
            dcc: map_records(roster, |roster| dcc_records(&roster)),
            places: map_records(locations, |locations| places(&locations)),
        }
    }
}

// Turns the records from one of JMRI's files into Dispatch-R's records. If that
// file is missing, this returns `Ok(None)`.
fn map_records<T, U>(result: ReadResult<T>, change: impl FnOnce(T) -> U) -> ReadResult<U> {
    result.map(|records| records.map(change))
}

fn read_file<T>(
    files: &dyn LayoutFiles,
    path: &Path,
    parse: fn(&[u8]) -> Result<T, RecordFileError>,
) -> ReadResult<T> {
    let Some(contents) = read_nonempty(files, path)? else {
        check_for_save(files, path)?;
        return Ok(None);
    };

    let records =
        parse(&contents).map_err(|error| JmriStorageError::Invalid(path.to_owned(), error))?;
    Ok(Some(records))
}

// TODO: If a file is still missing after several reads, treat the file as gone.
// When someone resets Operations, JMRI deletes the Operations files. The `.bak`
// files stay.
//
// During a save, JMRI renames the old file to .bak and then writes a new file.
// We look for the file itself too, because JMRI may have written it since we
// tried to read it.
fn check_for_save(files: &dyn LayoutFiles, path: &Path) -> Result<(), ReadError> {
    let folder = path.parent().unwrap_or(path);
    let entries = files.list(folder)?.unwrap_or_default();
    let mut backup = path.as_os_str().to_owned();
    backup.push(".bak");

    if entries
        .iter()
        .any(|entry| entry == path || *entry == *backup)
    {
        return Err(JmriStorageError::BeingSaved(path.to_owned()).into());
    }

    Ok(())
}
