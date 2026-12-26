//! Names the backups in `backups/` and chooses which ones to delete. See
//! section 6 of `docs/architecture/0007-saving-changes-to-a-layout.md` for the
//! rules.
//!
//! We choose the backups with our own code. [restic](https://restic.net/) keeps
//! backups in a format of its own, and a person could not restore a file
//! without restic. [prune-backup](https://github.com/junzh0u/prune-backup) 0.2
//! keeps the newest file of each hour, and our rules keep the oldest.
//!
//! TODO: copy the layout's whole folder before Dispatch-R first saves a file
//! there. If Dispatch-R damages a file that it did not make, a person needs
//! that copy. Do the same for a folder outside the layout's folder.
//!
//! TODO: name the backups of files outside the layout's folder. A home program
//! can keep its files there, and [`backup_path`] refuses them.

use std::collections::BTreeSet;
use std::fmt;
use std::path::{Component, Path, PathBuf};

use dispatchrr_core::PermanentId;
use time::format_description::StaticFormatDescription;
use time::macros::format_description;
use time::{Duration, OffsetDateTime, PlainDateTime, UtcOffset};

use crate::layout_access::EXTRAS_FOLDER;

/// Windows does not allow a colon in the name of a file.
const TIME_FORMAT: StaticFormatDescription =
    format_description!("[year]-[month]-[day]T[hour]-[minute]-[second]Z");
const LONGEST_AGE: Duration = Duration::days(30);

/// The reason that a file cannot have a backup.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BackupError {
    /// This path does not lead to a file inside the layout's folder.
    NotInTheLayout(PathBuf),
    /// This time has no date in UTC.
    NoSuchDay(OffsetDateTime),
}

/// Returns the path for a backup of `file`. `save` is the ID of the save that
/// replaces the file, and `time` is the time of that save.
///
/// # Errors
///
/// Returns a [`BackupError`] if `file` is absolute, is empty, or contains `..`,
/// or if `time` has no date in UTC.
pub fn backup_path(
    file: &Path,
    time: OffsetDateTime,
    save: PermanentId,
) -> Result<PathBuf, BackupError> {
    let outside = || BackupError::NotInTheLayout(file.to_owned());

    if file.file_name().is_none() {
        return Err(outside());
    }

    let mut path = Path::new(EXTRAS_FOLDER).join("backups");

    // For example, the backups of `operations/cars.xml` are in the folder
    // `dispatch-r/backups/operations/cars.xml`.
    for part in file.components() {
        match part {
            Component::Normal(name) => path.push(name),
            Component::CurDir => {}
            _ => return Err(outside()),
        }
    }

    let time = time
        .checked_to_offset(UtcOffset::UTC)
        .and_then(|in_utc| in_utc.format(TIME_FORMAT).ok())
        .ok_or(BackupError::NoSuchDay(time))?;
    path.push(format!("{time}.{save}"));

    if let Some(file_type) = file.extension() {
        path.as_mut_os_string().push(".");
        path.as_mut_os_string().push(file_type);
    }

    Ok(path)
}

/// Chooses which backups of one file to delete. `newest` is the backup from the
/// last save, and it stays. A file with a name that a person made up stays too.
/// Give all paths in the form that [`backup_path`] returns.
///
/// TODO: delete nothing if the clock may be wrong. If the clock is a month
/// ahead during one save, every backup except the newest is deleted.
pub fn outdated_backups(backups: &[PathBuf], newest: &Path, now: OffsetDateTime) -> Vec<PathBuf> {
    let mut dated: Vec<_> = backups
        .iter()
        .filter(|path| path.parent() == newest.parent())
        .filter_map(|path| Some((time_of(path)?, path)))
        .collect();
    dated.sort();

    let mut used_slots = BTreeSet::new();
    let mut outdated = Vec::new();

    for (time, path) in dated {
        let age = now - time;
        // One backup stays for each hour of the past 24 hours. For each earlier
        // day, one backup stays.
        let hour = (age <= Duration::DAY).then(|| time.hour());
        let is_first = used_slots.insert((time.date(), hour));

        if path != newest && (!is_first || age > LONGEST_AGE) {
            outdated.push(path.clone());
        }
    }

    outdated
}

impl fmt::Display for BackupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInTheLayout(file) => {
                write!(f, "{} is not in the layout's folder", file.display())
            }
            Self::NoSuchDay(time) => write!(f, "the time {time} has no date in UTC"),
        }
    }
}

impl std::error::Error for BackupError {}

/// Returns the time in the name of a backup. If [`backup_path`] could not have
/// made the name, the result is `None`.
fn time_of(backup: &Path) -> Option<OffsetDateTime> {
    let file_type = backup.parent()?.extension();

    if file_type.is_some() && backup.extension() != file_type {
        return None;
    }

    let name = match file_type {
        Some(_) => backup.file_stem()?,
        None => backup.file_name()?,
    };

    let (time, save) = name.to_str()?.split_once('.')?;
    save.parse::<PermanentId>().ok()?;
    Some(PlainDateTime::parse(time, TIME_FORMAT).ok()?.assume_utc())
}
