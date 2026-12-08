//! Where a JMRI profile keeps its Operations files and its roster, worked out
//! from its `profile.properties` files.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;

use java_properties::PropertiesError;

const USER_FILES_KEY: &str = "jmri-implementation.user-files";
const ROSTER_FOLDER_KEY: &str = "jmri-jmrit-roster.directory";
const PREFIXES: [(&str, Prefix); 5] = [
    ("profile:", Prefix::Profile),
    ("preference:", Prefix::Preference),
    ("settings:", Prefix::Settings),
    ("home:", Prefix::Home),
    ("program:", Prefix::Program),
];

/// A prefix, such as `home:`, that can start a path setting. Each one stands for a folder JMRI
/// knows.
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

/// A path setting in a profile: a plain path, or a prefix followed by a path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathSetting {
    /// The prefix the setting starts with, if it has one.
    pub prefix: Option<Prefix>,
    /// The path after the prefix, or the whole setting if it has no prefix.
    pub path: String,
}

impl PathSetting {
    fn from_value(value: &str) -> PathSetting {
        for (written, prefix) in PREFIXES {
            if let Some(path) = value.strip_prefix(written) {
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
}

/// The two folders a JMRI profile keeps its files in: the user-files folder and the roster folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileFolders {
    /// The user-files folder, which holds the `operations/` folder.
    pub user_files: PathSetting,
    /// The roster folder, which holds `roster.xml` and the `roster/` folder.
    pub roster_folder: PathSetting,
}

/// A `profile.properties` file that is not a valid Java properties file.
#[derive(Debug)]
pub enum ProfileError {
    /// The shared `profile/profile.properties` is not a valid properties file.
    Shared(PropertiesError),
    /// A computer's own `profile.properties`, in its folder under `profile/`, is not a valid
    /// properties file.
    Computer(PropertiesError),
}

impl ProfileFolders {
    /// Finds the user-files folder and the roster folder in the contents of the shared
    /// `profile/profile.properties` and, if given, of one computer's own `profile.properties`
    /// from its folder under `profile/`.
    ///
    /// An older profile keeps one `profile.properties` at the top of its folder. That file has no
    /// folder settings, so do not pass it: pass empty contents for the shared file and `None` for
    /// a computer's own file.
    ///
    /// # Errors
    ///
    /// Returns an error if either file is not a valid properties file.
    ///
    /// # Example
    ///
    /// ```
    /// use model_railroad_records::{Prefix, ProfileFolders};
    ///
    /// // The contents of profile/profile.properties.
    /// let shared: &[u8] = b"jmri-implementation.user-files=home\\:Club\n";
    /// // The contents of one computer's own file, profile/<its ID>/profile.properties.
    /// let computer: &[u8] = b"jmri-implementation.user-files=home\\:Mine\n";
    ///
    /// let folders = ProfileFolders::from_properties(shared, Some(computer))?;
    /// assert_eq!(folders.user_files.prefix, Some(Prefix::Home));
    /// assert_eq!(folders.user_files.path, "Mine");
    /// # Ok::<(), model_railroad_records::ProfileError>(())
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
        let roster_folder = shared.get(ROSTER_FOLDER_KEY).map_or_else(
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
                "a computer's own profile.properties, in its folder under profile/, \
                 is not a valid properties file: {error}"
            ),
        }
    }
}

impl Error for ProfileError {}

// JMRI uses a computer's own user-files setting only when the shared setting does
// not start with `profile:` (see the section "The folder" in
// docs/reference/jmri-inventory-files.md).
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
