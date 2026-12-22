//! Finds the Operations files and the roster of a layout kept in a
//! [JMRI](https://www.jmri.org/) profile folder.
//!
//! The rules are in the section "The folder" in
//! `docs/reference/jmri-inventory-files.md`.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::{fmt, fs, io};

use model_railroad_records::{JmriFolders, PathSettingError, ProfileError, ProfileFolders};

/// Where to look for a layout's files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutFolder {
    /// The layout's profile folder.
    pub profile: PathBuf,
    /// The ID of the computer whose settings to use: the name of a folder
    /// inside `profile/`.
    pub computer: Option<String>,
    /// JMRI's settings folder.
    pub settings: Option<PathBuf>,
    /// The user's home folder.
    pub home: Option<PathBuf>,
    /// The folder JMRI is installed in.
    pub program: Option<PathBuf>,
}

/// The paths of a layout's files. The files may be missing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutFiles {
    /// `OperationsLocationRoster.xml`, which lists the locations and tracks.
    pub locations: PathBuf,
    /// `OperationsCarRoster.xml`, which lists the cars.
    pub cars: PathBuf,
    /// `OperationsEngineRoster.xml`, which lists the locomotives.
    pub locomotives: PathBuf,
    /// The path of `roster.xml`, which lists the roster entries, or an error if
    /// the roster folder could not be worked out.
    pub roster: Result<PathBuf, PathSettingError>,
}

/// An error that stops the search for a layout's files.
#[derive(Debug)]
pub enum LayoutFolderError {
    /// This folder has no `profile/profile.properties`, and it is not an older
    /// profile with a `profile.properties` at the top.
    NotAProfile(PathBuf),
    /// This file or folder could not be read. A profile folder that does not
    /// exist gives this error too.
    Unreadable(PathBuf, io::Error),
    /// A `profile.properties` in this profile folder is not valid.
    InvalidProperties(PathBuf, ProfileError),
    /// This profile's user-files setting could not be turned into a path.
    UserFiles(PathBuf, PathSettingError),
}

impl LayoutFolder {
    /// Finds the layout's files from the settings in its profile folder.
    ///
    /// # Errors
    ///
    /// Returns [`LayoutFolderError`] if the folder is not a profile, or if its
    /// settings cannot be read or do not lead to a user-files folder.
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
        let operations = user_files.join("operations");
        folders.user_files = Some(user_files);
        let roster_folder = profile_folders.roster_folder.to_path(&folders);

        Ok(LayoutFiles {
            locations: operations.join("OperationsLocationRoster.xml"),
            cars: operations.join("OperationsCarRoster.xml"),
            locomotives: operations.join("OperationsEngineRoster.xml"),
            roster: roster_folder.map(|folder| folder.join("roster.xml")),
        })
    }

    fn read_settings(&self) -> Result<ProfileFolders, LayoutFolderError> {
        let settings_folder = self.profile.join("profile");

        let shared = match read_if_present(&settings_folder.join("profile.properties"))? {
            Some(contents) => contents,
            None => self.read_older_settings(&settings_folder)?,
        };

        let computer = match &self.computer {
            Some(id) => read_if_present(&settings_folder.join(id).join("profile.properties"))?,
            None => None,
        };

        ProfileFolders::from_properties(&shared, computer.as_deref())
            .map_err(|error| LayoutFolderError::InvalidProperties(self.profile.clone(), error))
    }

    // An older profile has a profile.properties at the top and no profile/
    // folder. That file holds no folder settings, so the result is empty.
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
                "{} is not a JMRI profile: it has no profile/profile.properties. (An older \
                 profile has a profile.properties at the top and no profile folder.)",
                folder.display()
            ),
            LayoutFolderError::Unreadable(path, error) => {
                write!(f, "{} could not be read: {error}", path.display())
            }
            LayoutFolderError::InvalidProperties(folder, error) => {
                write!(f, "{}: {error}", folder.display())
            }
            LayoutFolderError::UserFiles(folder, error) => write!(
                f,
                "{}: the user-files folder (jmri-implementation.user-files in \
                 profile.properties) could not be worked out: {error}",
                folder.display()
            ),
        }
    }
}

impl Error for LayoutFolderError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            LayoutFolderError::NotAProfile(_) => None,
            LayoutFolderError::Unreadable(_, error) => Some(error),
            LayoutFolderError::InvalidProperties(_, error) => Some(error),
            LayoutFolderError::UserFiles(_, error) => Some(error),
        }
    }
}
