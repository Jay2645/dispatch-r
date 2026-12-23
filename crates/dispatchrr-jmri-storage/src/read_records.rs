//! Reads the records of a [JMRI](https://www.jmri.org/) profile. While JMRI is
//! saving a file, the file can be missing, empty, or cut short.
//!
//! See "While JMRI is saving" in `docs/reference/jmri-inventory-files.md`.

use std::path::Path;

use dispatchrr_equipment::{
    Answer, EquipmentAnswers, EquipmentFolders, EquipmentStorage, LayoutFiles, Reason,
};
use jmri_records::{RecordFileError, read_cars, read_locations, read_locomotives, read_roster};

use crate::{JmriStorage, JmriStorageError, car_records, dcc_records, locomotive_records, places};

impl EquipmentStorage for JmriStorage {
    fn folders(&self, files: &dyn LayoutFiles) -> EquipmentFolders {
        self.profile_folders(files)
    }

    fn read(&self, files: &dyn LayoutFiles) -> EquipmentAnswers {
        let found = match self.find_files(files) {
            Ok(found) => found,
            Err(reason) => {
                return EquipmentAnswers {
                    places: Err(reason.clone()),
                    cars: Err(reason.clone()),
                    locomotives: Err(reason.clone()),
                    dcc: Err(reason),
                };
            }
        };

        let locations = read_file(files, &found.locations, read_locations);
        let known = locations.as_ref().ok().and_then(Option::as_deref);
        let cars = read_file(files, &found.cars, read_cars);
        let locomotives = read_file(files, &found.locomotives, read_locomotives);
        let roster = found.roster;
        let roster = roster.and_then(|roster| read_file(files, &roster, read_roster));

        EquipmentAnswers {
            cars: cars.map(|cars| Some(car_records(&cars?.entries, known))),
            locomotives: locomotives
                .map(|locomotives| Some(locomotive_records(&locomotives?.entries, known))),
            dcc: roster.map(|roster| Some(dcc_records(&roster?))),
            places: locations.map(|locations| Some(places(&locations?))),
        }
    }
}

fn read_file<T>(
    files: &dyn LayoutFiles,
    path: &Path,
    parse: fn(&[u8]) -> Result<T, RecordFileError>,
) -> Answer<T> {
    let Some(contents) = files.read(path)? else {
        check_for_save(files, path)?;
        return Ok(None);
    };

    if contents.is_empty() {
        return Err(JmriStorageError::EmptyFile(path.to_owned()).into());
    }

    let records =
        parse(&contents).map_err(|error| JmriStorageError::Invalid(path.to_owned(), error))?;
    Ok(Some(records))
}

// During a save, JMRI renames the old file to .bak and then writes a new file.
// We look for the file itself too, because JMRI may have written it since we
// tried to read it.
fn check_for_save(files: &dyn LayoutFiles, path: &Path) -> Result<(), Reason> {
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
