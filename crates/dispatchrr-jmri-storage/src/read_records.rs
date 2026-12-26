//! Reads the records of a [JMRI](https://www.jmri.org/) profile. While JMRI is
//! saving a file, the file can be missing, empty, or cut short.
//!
//! See "While JMRI is saving" in `docs/reference/jmri-inventory-files.md`.

use std::path::Path;

use dispatchrr_equipment::{
    EquipmentFolders, EquipmentResults, EquipmentStorage, LayoutFiles, ReadError, ReadResult,
    RecordType,
};
use jmri_records::{RecordFileError, read_cars, read_locations, read_locomotives, read_roster};

use crate::profile_files::{
    CARS_FILE, LOCATIONS_FILE, LOCOMOTIVES_FILE, ROSTER_FILE, read_nonempty,
};
use crate::{JmriStorage, JmriStorageError, car_records, dcc_records, locomotive_records, places};

impl EquipmentStorage for JmriStorage {
    fn folders(&self, files: &dyn LayoutFiles) -> EquipmentFolders {
        self.profile_folders(files)
    }

    fn read(&self, files: &dyn LayoutFiles) -> EquipmentResults {
        let found = match self.find_files(files) {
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

        // Read the locations after the cars and locomotives. Someone can add a
        // location and move a car there while we are reading.
        let cars = read_file(files, &found.cars, read_cars);
        let locomotives = read_file(files, &found.locomotives, read_locomotives);
        let locations = read_file(files, &found.locations, read_locations);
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

    // We read one of JMRI's files for each type of record.
    fn file_name(&self, records: RecordType, _: &ReadError) -> Option<String> {
        let name = match records {
            RecordType::Place => LOCATIONS_FILE,
            RecordType::Car => CARS_FILE,
            RecordType::Locomotive => LOCOMOTIVES_FILE,
            RecordType::Dcc => ROSTER_FILE,
        };

        Some(name.to_owned())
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
