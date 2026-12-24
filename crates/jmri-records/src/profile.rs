//! Reads a [JMRI](https://www.jmri.org/) profile's `profile.properties` files
//! to find its Operations files and roster.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};

use java_properties::PropertiesError;

const USER_FILES_KEY: &str = "jmri-implementation.user-files";
const ROSTER_FOLDER_KEY: &str = "jmri-jmrit-roster.directory";
const PREFIXES: [Prefix; 5] = [
    Prefix::Profile,
    Prefix::Preference,
    Prefix::Settings,
    Prefix::Home,
    Prefix::Program,
];

/// A prefix that starts a path setting and names one of the folders JMRI uses,
/// such as `home:` for the user's home folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prefix {
    /// `profile:`, the profile folder.
    Profile,
    /// `preference:`, the user-files folder.
    Preference,
    /// `settings:`, JMRI's settings folder.
    Settings,
    /// `home:`, the user's home folder.
    Home,
    /// `program:`, the folder JMRI is installed in.
    Program,
}

impl Prefix {
    fn as_written(self) -> &'static str {
        match self {
            Prefix::Profile => "profile:",
            Prefix::Preference => "preference:",
            Prefix::Settings => "settings:",
            Prefix::Home => "home:",
            Prefix::Program => "program:",
        }
    }
}

/// The folders that the prefixes stand for on this computer. A folder is `None`
/// if your program was not told where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JmriFolders {
    /// The profile folder, for `profile:`.
    pub profile: PathBuf,
    /// The user-files folder, for `preference:`.
    pub user_files: Option<PathBuf>,
    /// JMRI's settings folder, for `settings:`.
    pub settings: Option<PathBuf>,
    /// The user's home folder, for `home:`.
    pub home: Option<PathBuf>,
    /// The folder JMRI is installed in, for `program:`.
    pub program: Option<PathBuf>,
}

impl JmriFolders {
    fn folder(&self, prefix: Prefix) -> Option<&Path> {
        match prefix {
            Prefix::Profile => Some(&self.profile),
            Prefix::Preference => self.user_files.as_deref(),
            Prefix::Settings => self.settings.as_deref(),
            Prefix::Home => self.home.as_deref(),
            Prefix::Program => self.program.as_deref(),
        }
    }
}

/// A path setting in a profile: either a plain path or a prefix followed by a
/// path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathSetting {
    /// The prefix at the start of the setting. If the setting has no prefix,
    /// the value is `None`.
    pub prefix: Option<Prefix>,
    /// The path after the prefix, or the whole setting if it has no prefix.
    pub path: String,
}

impl PathSetting {
    fn from_value(value: &str) -> PathSetting {
        for prefix in PREFIXES {
            if let Some(path) = value.strip_prefix(prefix.as_written()) {
                let path = path.to_owned();
                return PathSetting {
                    prefix: Some(prefix),
                    path,
                };
            }
        }

        let path = value.to_owned();
        PathSetting { prefix: None, path }
    }

    /// Returns the setting as a path on this computer. If a relative path
    /// follows a prefix, the path starts from the prefix's folder. An absolute
    /// path stays as it is.
    ///
    /// # Errors
    ///
    /// If `folders` has no folder for the prefix, the function returns an
    /// error. A relative path with no prefix also returns an error.
    ///
    /// # Example
    ///
    /// ```
    /// use std::path::{Path, PathBuf};
    ///
    /// use jmri_records::{JmriFolders, PathSetting, Prefix};
    ///
    /// let folders = JmriFolders {
    ///     profile: PathBuf::from("/trains/Club.jmri"),
    ///     user_files: None,
    ///     settings: None,
    ///     home: Some(PathBuf::from("/home/someone")),
    ///     program: None,
    /// };
    /// // The setting `home:Club` in a profile.properties file.
    /// let setting = PathSetting {
    ///     prefix: Some(Prefix::Home),
    ///     path: "Club".to_owned(),
    /// };
    ///
    /// assert_eq!(setting.to_path(&folders)?, Path::new("/home/someone/Club"));
    /// # Ok::<(), jmri_records::PathSettingError>(())
    /// ```
    pub fn to_path(&self, folders: &JmriFolders) -> Result<PathBuf, PathSettingError> {
        let path = Path::new(&self.path);

        if path.is_absolute() {
            return Ok(path.to_owned());
        }

        let Some(prefix) = self.prefix else {
            return Err(PathSettingError::NotAbsolute(self.path.clone()));
        };

        let folder = folders
            .folder(prefix)
            .ok_or(PathSettingError::MissingFolder(prefix))?;
        Ok(folder.join(path))
    }
}

/// Why a path setting could not be turned into a path on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathSettingError {
    /// No folder was given for the prefix that the setting starts with.
    MissingFolder(Prefix),
    /// This path has no prefix, and it is not absolute on this computer.
    NotAbsolute(String),
}

impl fmt::Display for PathSettingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PathSettingError::MissingFolder(prefix) => {
                write!(f, "no folder was given for {}", prefix.as_written())
            }
            PathSettingError::NotAbsolute(path) => write!(
                f,
                "the path \"{path}\" has no prefix and is not absolute on this computer"
            ),
        }
    }
}

impl Error for PathSettingError {}

/// The folders that hold a profile's Operations files and roster.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileFolders {
    /// The user-files folder, which holds the `operations/` folder.
    pub user_files: PathSetting,
    /// The roster folder, which holds `roster.xml` and the `roster/` folder.
    pub roster_folder: PathSetting,
}

/// An error for a `profile.properties` file that is not a valid Java-style
/// properties file.
#[derive(Debug)]
pub enum ProfileError {
    /// The shared `profile/profile.properties` is not a valid properties file.
    Shared(PropertiesError),
    /// A per-computer `profile/<computer ID>/profile.properties` is not a valid
    /// properties file.
    Computer(PropertiesError),
}

impl ProfileFolders {
    /// Finds the user-files and roster folders from the shared
    /// `profile.properties` and an optional per-computer `profile.properties`.
    /// If an older profile has neither, pass empty contents and `None`.
    ///
    /// # Errors
    ///
    /// Returns an error if either file is not a valid properties file.
    ///
    /// # Example
    ///
    /// ```
    /// use jmri_records::{Prefix, ProfileFolders};
    ///
    /// // The contents of profile/profile.properties.
    /// let shared: &[u8] = b"jmri-implementation.user-files=home\\:Club\n";
    /// // The contents of profile/<computer ID>/profile.properties.
    /// let computer: &[u8] = b"jmri-implementation.user-files=home\\:Mine\n";
    ///
    /// let folders = ProfileFolders::from_properties(shared, Some(computer))?;
    /// assert_eq!(folders.user_files.prefix, Some(Prefix::Home));
    /// assert_eq!(folders.user_files.path, "Mine");
    /// # Ok::<(), jmri_records::ProfileError>(())
    /// ```
    pub fn from_properties(
        shared_settings: &[u8],
        computer_settings: Option<&[u8]>,
    ) -> Result<ProfileFolders, ProfileError> {
        let shared = java_properties::read(shared_settings).map_err(ProfileError::Shared)?;
        let computer = computer_settings
            .map(java_properties::read)
            .transpose()
            .map_err(ProfileError::Computer)?;

        let user_files = user_files(&shared, computer.as_ref());
        let roster_folder = shared
            .get(ROSTER_FOLDER_KEY)
            .filter(|value| !value.is_empty())
            .map_or_else(
                || user_files.clone(),
                |value| PathSetting::from_value(value),
            );
        Ok(ProfileFolders {
            user_files,
            roster_folder,
        })
    }
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProfileError::Shared(error) => write!(
                f,
                "profile/profile.properties is not a valid properties file: {error}"
            ),
            ProfileError::Computer(error) => write!(
                f,
                "a per-computer profile.properties is not a valid properties file: {error}"
            ),
        }
    }
}

impl Error for ProfileError {}

// If the shared user-files setting starts with `profile:`, JMRI ignores the
// per-computer user-files setting.
fn user_files(
    shared: &HashMap<String, String>,
    computer: Option<&HashMap<String, String>>,
) -> PathSetting {
    let shared_value = shared
        .get(USER_FILES_KEY)
        .map_or("profile:", String::as_str);
    let shared_setting = PathSetting::from_value(shared_value);

    if shared_setting.prefix == Some(Prefix::Profile) {
        return shared_setting;
    }

    match computer.and_then(|computer| computer.get(USER_FILES_KEY)) {
        Some(value) => PathSetting::from_value(value),
        None => shared_setting,
    }
}
