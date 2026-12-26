//! [JMRI](https://www.jmri.org/) keeps the settings of each layout in a profile
//! folder. This module reads those settings to find the layout's Operations
//! files and its roster.
//!
//! See "The folder" in `docs/reference/jmri-inventory-files.md` for how JMRI
//! chooses where to keep these files.

use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use dispatchrr_equipment::{EquipmentFolders, LayoutFiles, ReadError, ReadResult};
use jmri_records::{JmriFolders, PathSettingError, ProfileError, ProfileFolders, RecordFileError};

pub(crate) const LOCATIONS_FILE: &str = "OperationsLocationRoster.xml";
pub(crate) const CARS_FILE: &str = "OperationsCarRoster.xml";
pub(crate) const LOCOMOTIVES_FILE: &str = "OperationsEngineRoster.xml";
pub(crate) const ROSTER_FILE: &str = "roster.xml";

/// The storage module for JMRI. A profile can use several folders on this
/// computer. If a folder is `None` here, Dispatch-R cannot use a setting that
/// starts with the prefix of that folder, such as `home:`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JmriStorage {
    /// JMRI gives each computer an ID and can keep settings for it in
    /// `profile/<ID>/`. Give an ID here to use that computer's settings along
    /// with the shared ones.
    pub computer: Option<String>,
    /// JMRI's settings folder.
    pub settings: Option<PathBuf>,
    /// The user's home folder.
    pub home: Option<PathBuf>,
    /// The folder JMRI is installed in.
    pub program: Option<PathBuf>,
}

/// The paths of a layout's files. Any of the files may be missing.
#[derive(Debug)]
pub struct ProfileFiles {
    /// The path of `OperationsLocationRoster.xml`. This file lists the
    /// locations and tracks.
    pub locations: PathBuf,
    /// The path of `OperationsCarRoster.xml`. This file lists the cars.
    pub cars: PathBuf,
    /// The path of `OperationsEngineRoster.xml`. This file lists the
    /// locomotives.
    pub locomotives: PathBuf,
    /// The path of `roster.xml`. This file lists the roster entries. If JMRI's
    /// setting for the roster folder cannot be used, this field holds the
    /// reason.
    pub roster: Result<PathBuf, ReadError>,
}

/// A problem with the files of a JMRI profile.
#[derive(Debug)]
pub enum JmriStorageError {
    /// This folder has no `profile/profile.properties`, so it is not a JMRI
    /// profile. An older profile is still accepted if it has a
    /// `profile.properties` at the top and no `profile/` folder.
    NotAProfile(PathBuf),
    /// This file is empty. JMRI may be saving the file. Wait a moment and try
    /// again.
    EmptyFile(PathBuf),
    /// This file is missing, but its `.bak` file is there. JMRI may be saving
    /// the file now. If someone resets Operations in JMRI, the file goes
    /// missing too. The reset keeps the `.bak` file.
    BeingSaved(PathBuf),
    /// This file was read, but its contents are not valid. The file may be cut
    /// short because JMRI is saving it.
    Invalid(PathBuf, RecordFileError),
    /// One of the `profile.properties` files in this profile folder has a
    /// mistake in it. Look in the [`ProfileError`] to see which file it is.
    InvalidProperties(PathBuf, ProfileError),
    /// This profile's user-files setting could not be turned into a path.
    UserFiles(PathBuf, PathSettingError),
    /// This profile's roster setting could not be turned into a path.
    Roster(PathBuf, PathSettingError),
}

// The Operations files are in the user-files folder.
struct FoundFolders {
    user_files: PathBuf,
    roster: Result<PathBuf, ReadError>,
}

impl JmriStorage {
    // Returns the folders for the places, cars, locomotives, and DCC records.
    // The places, cars, and locomotives are in the user-files folder. The DCC
    // records are in the roster folder. If the roster setting cannot be used,
    // the folder for the DCC records is `None`. If the profile's settings
    // cannot be read, every folder is `None`.
    pub(crate) fn profile_folders(&self, files: &dyn LayoutFiles) -> EquipmentFolders {
        let Ok(found) = self.find_folders(files) else {
            return EquipmentFolders::default();
        };

        let user_files = Some(found.user_files);
        EquipmentFolders {
            places: user_files.clone(),
            cars: user_files.clone(),
            locomotives: user_files,
            dcc: found.roster.ok(),
        }
    }

    /// Finds the layout's files from the settings in its profile folder.
    ///
    /// # Errors
    ///
    /// Fails if the folder is not a JMRI profile. Also fails if JMRI's setting
    /// for the user-files folder cannot be used.
    pub fn find_files(&self, files: &dyn LayoutFiles) -> Result<ProfileFiles, ReadError> {
        let found = self.find_folders(files)?;
        let operations = found.user_files.join("operations");
        let roster = found.roster.map(|folder| folder.join(ROSTER_FILE));

        Ok(ProfileFiles {
            locations: operations.join(LOCATIONS_FILE),
            cars: operations.join(CARS_FILE),
            locomotives: operations.join(LOCOMOTIVES_FILE),
            roster,
        })
    }

    fn find_folders(&self, files: &dyn LayoutFiles) -> Result<FoundFolders, ReadError> {
        let profile = files.layout_folder();
        let profile_folders = self.read_settings(files)?;
        let mut folders = JmriFolders {
            profile: profile.to_owned(),
            user_files: None,
            settings: self.settings.clone(),
            home: self.home.clone(),
            program: self.program.clone(),
        };

        let user_files = profile_folders
            .user_files
            .to_path(&folders)
            .map_err(|error| JmriStorageError::UserFiles(profile.to_owned(), error))?;
        folders.user_files = Some(user_files.clone());

        let roster = profile_folders
            .roster_folder
            .to_path(&folders)
            .map_err(|error| JmriStorageError::Roster(profile.to_owned(), error).into());
        Ok(FoundFolders { user_files, roster })
    }

    fn read_settings(&self, files: &dyn LayoutFiles) -> Result<ProfileFolders, ReadError> {
        let profile = files.layout_folder();
        let settings_folder = profile.join("profile");
        let shared = settings_folder.join("profile.properties");

        let shared = match read_nonempty(files, &shared)? {
            Some(contents) => contents,
            None => Self::read_older_settings(files, &settings_folder)?,
        };

        let computer = match &self.computer {
            Some(id) => {
                let computer = settings_folder.join(id).join("profile.properties");
                read_nonempty(files, &computer)?
            }
            None => None,
        };

        let folders = ProfileFolders::from_properties(&shared, computer.as_deref())
            .map_err(|error| JmriStorageError::InvalidProperties(profile.to_owned(), error))?;
        Ok(folders)
    }

    // Older versions of JMRI put profile.properties at the top of the layout's
    // folder. Newer versions put it in a profile/ folder. A profile/ folder
    // with no profile.properties in it is an error. In older versions,
    // profile.properties has no settings for the user files or the roster.
    fn read_older_settings(
        files: &dyn LayoutFiles,
        settings_folder: &Path,
    ) -> Result<Vec<u8>, ReadError> {
        let profile = files.layout_folder();
        let has_settings_folder = files.list(settings_folder)?.is_some();
        let older_file = files.read(&profile.join("profile.properties"))?;

        if has_settings_folder || older_file.is_none() {
            return Err(JmriStorageError::NotAProfile(profile.to_owned()).into());
        }

        Ok(Vec::new())
    }
}

// While JMRI is saving a file, the file can be empty for a moment. If we
// accepted an empty settings file, we would look for the layout's files in the
// wrong folder. If we accepted an empty list of cars, the layout would look
// like it had no cars.
pub(crate) fn read_nonempty(files: &dyn LayoutFiles, path: &Path) -> ReadResult<Vec<u8>> {
    let contents = files.read(path)?;

    if contents.as_ref().is_some_and(Vec::is_empty) {
        return Err(JmriStorageError::EmptyFile(path.to_owned()).into());
    }

    Ok(contents)
}

impl From<JmriStorageError> for ReadError {
    fn from(error: JmriStorageError) -> Self {
        Arc::new(error)
    }
}

impl fmt::Display for JmriStorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JmriStorageError::NotAProfile(folder) => write!(
                f,
                "{} is not a JMRI profile, because profile/profile.properties is missing",
                folder.display()
            ),
            JmriStorageError::EmptyFile(path) => {
                write!(f, "{} is empty. JMRI may be saving it now", path.display())
            }
            JmriStorageError::BeingSaved(path) => {
                write!(
                    f,
                    "{} is missing. JMRI may be saving it now. If this message stays, the .bak file beside it may be an old backup",
                    path.display()
                )
            }
            JmriStorageError::Invalid(path, error) => write!(
                f,
                "{} is not valid: {error}. JMRI may be saving it now",
                path.display()
            ),
            JmriStorageError::InvalidProperties(folder, error) => {
                write!(f, "{}: {error}", folder.display())
            }
            JmriStorageError::UserFiles(folder, error) => write!(
                f,
                "{}: the setting jmri-implementation.user-files in profile.properties \
                 cannot be used: {error}",
                folder.display()
            ),
            JmriStorageError::Roster(folder, error) => write!(
                f,
                "{}: the setting jmri-jmrit-roster.directory in profile.properties \
                 cannot be used: {error}",
                folder.display()
            ),
        }
    }
}

impl Error for JmriStorageError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            JmriStorageError::NotAProfile(_)
            | JmriStorageError::EmptyFile(_)
            | JmriStorageError::BeingSaved(_) => None,
            JmriStorageError::Invalid(_, error) => Some(error),
            JmriStorageError::InvalidProperties(_, error) => Some(error),
            JmriStorageError::UserFiles(_, error) | JmriStorageError::Roster(_, error) => {
                Some(error)
            }
        }
    }
}
