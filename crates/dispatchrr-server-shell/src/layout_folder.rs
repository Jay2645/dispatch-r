//! [JMRI](https://www.jmri.org/) keeps the settings of each layout in a profile
//! folder. This module reads those settings to find the layout's Operations
//! files and its roster.
//!
//! See "The folder" in `docs/reference/jmri-inventory-files.md` for how JMRI
//! chooses where to keep these files.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::{fmt, fs, io};

use model_railroad_records::{JmriFolders, PathSettingError, ProfileError, ProfileFolders};

/// Where to look for a layout's files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutFolder {
    /// The layout's profile folder.
    pub profile: PathBuf,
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
pub struct LayoutFiles {
    /// `OperationsLocationRoster.xml`, which lists the locations and tracks.
    pub locations: PathBuf,
    /// `OperationsCarRoster.xml`, which lists the cars.
    pub cars: PathBuf,
    /// `OperationsEngineRoster.xml`, which lists the locomotives.
    pub locomotives: PathBuf,
    /// `roster.xml`, which lists the roster entries. If the roster's folder
    /// cannot be found or read, you get an error here instead of a path.
    pub roster: Result<PathBuf, LayoutFolderError>,
}

/// The reason a layout's files could not be found.
#[derive(Debug)]
pub enum LayoutFolderError {
    /// This folder has no `profile/profile.properties`, so it is not a JMRI
    /// profile. An older profile is still accepted if it has a
    /// `profile.properties` at the top and no `profile/` folder.
    NotAProfile(PathBuf),
    /// This file or folder could not be read. You also get this error when the
    /// profile, user-files, or roster folder does not exist.
    Unreadable(PathBuf, io::Error),
    /// This `profile.properties` file is empty. JMRI empties the file for a
    /// moment during each save, so try again.
    EmptySettings(PathBuf),
    /// One of the `profile.properties` files in this profile folder has a
    /// mistake in it. Look in the [`ProfileError`] to see which file it is.
    InvalidProperties(PathBuf, ProfileError),
    /// This profile's user-files setting could not be turned into a path.
    UserFiles(PathBuf, PathSettingError),
    /// This profile's roster setting could not be turned into a path.
    Roster(PathBuf, PathSettingError),
}

impl LayoutFolder {
    /// Finds the layout's files from the settings in its profile folder.
    ///
    /// # Errors
    ///
    /// Returns a [`LayoutFolderError`] if the folder is not a JMRI profile, or
    /// if its user-files folder cannot be found or read.
    pub fn find_files(&self) -> Result<LayoutFiles, LayoutFolderError> {
        let profile_folders = self.read_settings()?;
        let mut folders = JmriFolders {
            profile: self.profile.clone(),
            user_files: None,
            settings: self.settings.clone(),
            home: self.home.clone(),
            program: self.program.clone(),
        };

        let user_files = profile_folders
            .user_files
            .to_path(&folders)
            .map_err(|error| LayoutFolderError::UserFiles(self.profile.clone(), error))?;
        check_folder(&user_files)?;
        let operations = user_files.join("operations");
        folders.user_files = Some(user_files);

        Ok(LayoutFiles {
            locations: operations.join("OperationsLocationRoster.xml"),
            cars: operations.join("OperationsCarRoster.xml"),
            locomotives: operations.join("OperationsEngineRoster.xml"),
            roster: self.find_roster(&profile_folders, &folders),
        })
    }

    fn find_roster(
        &self,
        profile_folders: &ProfileFolders,
        folders: &JmriFolders,
    ) -> Result<PathBuf, LayoutFolderError> {
        let roster_folder = profile_folders
            .roster_folder
            .to_path(folders)
            .map_err(|error| LayoutFolderError::Roster(self.profile.clone(), error))?;
        check_folder(&roster_folder)?;
        Ok(roster_folder.join("roster.xml"))
    }

    fn read_settings(&self) -> Result<ProfileFolders, LayoutFolderError> {
        let settings_folder = self.profile.join("profile");

        let shared = match read_settings_file(&settings_folder.join("profile.properties"))? {
            Some(contents) => contents,
            None => self.read_older_settings(&settings_folder)?,
        };

        let computer = match &self.computer {
            Some(id) => read_settings_file(&settings_folder.join(id).join("profile.properties"))?,
            None => None,
        };

        ProfileFolders::from_properties(&shared, computer.as_deref())
            .map_err(|error| LayoutFolderError::InvalidProperties(self.profile.clone(), error))
    }

    // Older versions of JMRI put profile.properties at the top of the layout's
    // folder. Newer versions put it in a profile/ folder. A profile/ folder
    // with no profile.properties in it is an error. In older versions,
    // profile.properties has no settings for the user files or the roster.
    fn read_older_settings(&self, settings_folder: &Path) -> Result<Vec<u8>, LayoutFolderError> {
        fs::metadata(&self.profile)
            .map_err(|error| LayoutFolderError::Unreadable(self.profile.clone(), error))?;
        let has_settings_folder = settings_folder
            .try_exists()
            .map_err(|error| LayoutFolderError::Unreadable(settings_folder.to_owned(), error))?;
        let older_file = read_if_present(&self.profile.join("profile.properties"))?;

        if has_settings_folder || older_file.is_none() {
            return Err(LayoutFolderError::NotAProfile(self.profile.clone()));
        }

        Ok(Vec::new())
    }
}

// If a drive is not connected, its folders are missing. Without this check, the
// layout would look empty.
fn check_folder(folder: &Path) -> Result<(), LayoutFolderError> {
    fs::read_dir(folder)
        .map(drop)
        .map_err(|error| LayoutFolderError::Unreadable(folder.to_owned(), error))
}

fn read_settings_file(path: &Path) -> Result<Option<Vec<u8>>, LayoutFolderError> {
    let contents = read_if_present(path)?;

    if contents.as_ref().is_some_and(Vec::is_empty) {
        return Err(LayoutFolderError::EmptySettings(path.to_owned()));
    }

    Ok(contents)
}

fn read_if_present(path: &Path) -> Result<Option<Vec<u8>>, LayoutFolderError> {
    match fs::read(path) {
        Ok(contents) => Ok(Some(contents)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(LayoutFolderError::Unreadable(path.to_owned(), error)),
    }
}

impl fmt::Display for LayoutFolderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LayoutFolderError::NotAProfile(folder) => write!(
                f,
                "{} is not a JMRI profile, because profile/profile.properties is missing",
                folder.display()
            ),
            LayoutFolderError::Unreadable(path, error) => {
                write!(f, "{} could not be read: {error}", path.display())
            }
            LayoutFolderError::EmptySettings(path) => {
                write!(f, "{} is empty. JMRI may be saving it now", path.display())
            }
            LayoutFolderError::InvalidProperties(folder, error) => {
                write!(f, "{}: {error}", folder.display())
            }
            LayoutFolderError::UserFiles(folder, error) => write!(
                f,
                "{}: the setting jmri-implementation.user-files in profile.properties \
                 cannot be used: {error}",
                folder.display()
            ),
            LayoutFolderError::Roster(folder, error) => write!(
                f,
                "{}: the setting jmri-jmrit-roster.directory in profile.properties \
                 cannot be used: {error}",
                folder.display()
            ),
        }
    }
}

impl Error for LayoutFolderError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            LayoutFolderError::NotAProfile(_) | LayoutFolderError::EmptySettings(_) => None,
            LayoutFolderError::Unreadable(_, error) => Some(error),
            LayoutFolderError::InvalidProperties(_, error) => Some(error),
            LayoutFolderError::UserFiles(_, error) | LayoutFolderError::Roster(_, error) => {
                Some(error)
            }
        }
    }
}
