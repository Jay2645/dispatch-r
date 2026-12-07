//! Where a layout folder keeps its Operations files and its roster, read from the profile's
//! settings and never assumed. The crate does no I/O: the caller reads the settings files and
//! hands over what they hold.

use std::collections::HashMap;
use std::path::PathBuf;

use crate::error::Error;

const USER_FILES_KEY: &str = "jmri-implementation.user-files";
const ROSTER_KEY: &str = "jmri-jmrit-roster.directory";
const SHARED_FILE: &str = "profile/profile.properties";
const OWN_FILE: &str = "profile/<computer>/profile.properties";

/// The folder of the Operations files, inside the user-files location.
pub const OPERATIONS_FOLDER: &str = "operations";
/// The places file, inside [`OPERATIONS_FOLDER`].
pub const LOCATIONS_FILE: &str = "OperationsLocationRoster.xml";
/// The cars file, inside [`OPERATIONS_FOLDER`].
pub const CARS_FILE: &str = "OperationsCarRoster.xml";
/// The Operations locomotives file, inside [`OPERATIONS_FOLDER`].
pub const ENGINES_FILE: &str = "OperationsEngineRoster.xml";
/// The Operations settings file, inside [`OPERATIONS_FOLDER`].
pub const SETTINGS_FILE: &str = "Operations.xml";
/// The roster's index, inside the roster location.
pub const ROSTER_INDEX_FILE: &str = "roster.xml";
/// The folder of the per-locomotive files, inside the roster location.
pub const ROSTER_FILES_FOLDER: &str = "roster";

/// A place a setting names, as its prefix says. The path is what follows the prefix, as
/// written; joining it to the place the prefix names is the caller's job. A prefix followed by
/// a full path (`home:/srv/x`, `profile:C:\x`) is that full path: [`FolderLocation::Absolute`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderLocation {
    /// `profile:`, inside the layout folder. The path is relative and never climbs out with
    /// `..`.
    Profile(PathBuf),
    /// `preference:`, inside the user-files location. The path is relative and never climbs
    /// out with `..`.
    Preference(PathBuf),
    /// `settings:`, inside JMRI's settings folder.
    Settings(PathBuf),
    /// `home:`, inside the user's home folder.
    Home(PathBuf),
    /// `program:`, inside JMRI's own install.
    Program(PathBuf),
    /// A full path, Unix-style (`/srv/x`) or Windows-style (`C:\x`, `C:/x`, `\\server\x`):
    /// a value with no prefix, or what follows a prefix. It is the text as written, not a
    /// path: whether it is a full path on the system running this is for the caller to
    /// decide (`D:\x` is not one on Linux).
    Absolute(String),
}

/// Where a layout folder keeps its files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locations {
    /// The user-files location, which holds [`OPERATIONS_FOLDER`]. It is never
    /// [`FolderLocation::Preference`], which would point at itself.
    pub user_files: FolderLocation,
    /// The roster's location, which holds [`ROSTER_INDEX_FILE`] and [`ROSTER_FILES_FOLDER`].
    /// A [`FolderLocation::Preference`] here is inside `user_files`. With no setting of its
    /// own it is the same as `user_files`.
    pub roster: FolderLocation,
}

/// Works out where a layout folder keeps its user files and its roster from the contents of
/// its settings files, which the caller reads.
///
/// `shared` is `profile/profile.properties`, and `own` is the same file inside one
/// computer's folder, `profile/<computer>/`, when the caller found one. `older_profile` says
/// the folder has no `profile/` folder but has a `profile.properties` at its top: such a
/// profile has no location settings, so with no `shared` the defaults apply. It is used only
/// then: `shared`, when given, is always read. The
/// shared settings are read first. A computer's own user-files value is used only when the
/// shared value does not start with `profile:`; its roster value is never read. A value
/// that points outside the folder is returned as such, not refused: the caller decides.
///
/// # Errors
/// Returns an error if there are no shared settings and the profile is not an older one, a
/// settings file is not a valid properties file, a location is not a form this reader
/// knows, or a `profile:` or `preference:` location climbs out of its folder with `..`.
pub fn find_locations(
    shared: Option<&[u8]>,
    own: Option<&[u8]>,
    older_profile: bool,
) -> Result<Locations, Error> {
    let shared = match (shared, older_profile) {
        (Some(bytes), _) => read_properties(SHARED_FILE, bytes)?,
        (None, true) => Settings::new(),
        (None, false) => return Err(Error::NotAProfile),
    };
    let own = own
        .map(|bytes| read_properties(OWN_FILE, bytes))
        .transpose()?
        .unwrap_or_default();

    let user_files_value = user_files_value(&shared, &own);
    let user_files = parse(USER_FILES_KEY, &user_files_value)?;
    if matches!(user_files, FolderLocation::Preference(_)) {
        return Err(not_understood(USER_FILES_KEY, &user_files_value));
    }
    let roster = match shared.get(ROSTER_KEY) {
        // An empty roster value is the `preference:` prefix with nothing after it.
        Some(value) if value.is_empty() => parse(ROSTER_KEY, "preference:")?,
        Some(value) => parse(ROSTER_KEY, value)?,
        None => user_files.clone(),
    };
    Ok(Locations { user_files, roster })
}

type Settings = HashMap<String, String>;

fn read_properties(file: &str, bytes: &[u8]) -> Result<Settings, Error> {
    java_properties::read(bytes).map_err(|problem| Error::BadProperties {
        file: file.to_string(),
        reason: problem.to_string(),
    })
}

/// The user-files value: the shared one, which counts as `profile:` when missing; a
/// computer's own replaces it only when the shared one does not start with `profile:`.
fn user_files_value(shared: &Settings, own: &Settings) -> String {
    let value = shared
        .get(USER_FILES_KEY)
        .map_or("profile:", String::as_str);
    if value.starts_with("profile:") {
        return value.to_string();
    }
    own.get(USER_FILES_KEY)
        .map_or_else(|| value.to_string(), Clone::clone)
}

fn not_understood(key: &str, value: &str) -> Error {
    Error::LocationNotUnderstood {
        key: key.to_string(),
        value: value.to_string(),
    }
}

/// A prefix, what it makes of the path after it, and whether that path must stay inside.
type Prefix = (&'static str, fn(PathBuf) -> FolderLocation, bool);

/// Reads a location value by its prefix. What follows a prefix is a full path when it looks
/// like one, whatever the prefix says.
fn parse(key: &str, value: &str) -> Result<FolderLocation, Error> {
    let prefixes: [Prefix; 5] = [
        ("profile:", FolderLocation::Profile, true),
        ("preference:", FolderLocation::Preference, true),
        ("settings:", FolderLocation::Settings, false),
        ("home:", FolderLocation::Home, false),
        ("program:", FolderLocation::Program, false),
    ];
    for (prefix, make, must_stay_inside) in prefixes {
        let Some(rest) = value.strip_prefix(prefix) else {
            continue;
        };
        if is_absolute(rest) {
            return Ok(FolderLocation::Absolute(rest.to_string()));
        }
        if must_stay_inside {
            stays_inside(key, value, rest)?;
        }
        return Ok(make(PathBuf::from(rest)));
    }
    if is_absolute(value) {
        return Ok(FolderLocation::Absolute(value.to_string()));
    }
    Err(not_understood(key, value))
}

/// Refuses a path that climbs out of the folder it is meant to be inside.
fn stays_inside(key: &str, value: &str, rest: &str) -> Result<(), Error> {
    let climbs = rest.split(['/', '\\']).any(|part| part == "..");
    if climbs {
        return Err(Error::LocationOutsideFolder {
            key: key.to_string(),
            value: value.to_string(),
        });
    }
    Ok(())
}

/// Whether a value is a full path on Unix or on Windows, whatever system this runs on: it
/// starts with a slash or a backslash (which includes `\\server`), or with a drive, a letter
/// and a colon.
fn is_absolute(value: &str) -> bool {
    let bytes = value.as_bytes();
    let drive = matches!(bytes, [letter, b':', ..] if letter.is_ascii_alphabetic());
    drive || value.starts_with('/') || value.starts_with('\\')
}
