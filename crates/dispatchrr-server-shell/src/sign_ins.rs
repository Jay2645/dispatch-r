//! This module keeps the install's sign-ins. They are in the file
//! `sign-ins.json` in the data folder, and the server also holds them in
//! memory. See sections 4, 6, and 9 of record 0011 for the rules.
//!
//! TODO: add roles, invites, and a note of each reset link that was used. A
//! club needs them to let more people in. Record 0011 puts them in the same
//! file.

use std::collections::BTreeSet;
use std::error::Error;
use std::io::{self, ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, RwLock};
use std::{fmt, fs};

use atomic_write_file::AtomicWriteFile;
use dispatchrr_core::{PermanentId, Permission, Permissions};
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use crate::password::PasswordHash;

const FILE_NAME: &str = "sign-ins.json";

/// The sign-in of a person or of a shared computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignIn {
    /// The ID stays the same if the name changes.
    pub id: PermanentId,
    /// The name that a person types to sign in. A shared computer has a name
    /// too, such as `Club computer`.
    pub name: String,
    /// Whether a person or a shared computer uses this sign-in.
    pub kind: SignInKind,
    /// The permissions that this sign-in was given.
    pub permissions: Permissions,
}

impl SignIn {
    fn waiting_id(&self) -> Option<PermanentId> {
        match self.kind {
            SignInKind::Person { waiting_id, .. } => waiting_id,
            SignInKind::SharedComputer => None,
        }
    }
}

/// Whether a person or a shared computer uses a sign-in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum SignInKind {
    /// A person who signs in with a password.
    Person {
        /// The hash of the person's password.
        password: PasswordHash,
        /// The first person signs in before any layout has a record of that
        /// person. The record gets this ID when it is made.
        ///
        /// TODO: keep the ID of the person's record in each layout. If a layout
        /// has no record of a person, that person can change nothing in the
        /// layout.
        waiting_id: Option<PermanentId>,
    },
    /// A computer that people take turns using. It has no password.
    SharedComputer,
}

/// All the sign-ins of this copy of Dispatch-R. If a list of sign-ins breaks
/// one of the rules in [`SignInRefusal`], the list is refused.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<SignIn>", into = "Vec<SignIn>")]
pub struct SignInList(Vec<SignIn>);

/// Why a list of sign-ins was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SignInRefusal {
    /// A sign-in has no name.
    NoName,
    /// Two sign-ins have this name. Capital letters make no difference.
    NameTaken(String),
    /// This ID is used twice. Two sign-ins have the ID, or a person waits for a
    /// record with an ID that someone else already has.
    IdTaken(PermanentId),
    /// No sign-in holds [`Permission::EVERYTHING`]. At least one sign-in must
    /// always hold it, so that someone can give every permission.
    NobodyHoldsEverything,
    /// The sign-in with this name has a waiting ID and does not hold
    /// [`Permission::EVERYTHING`]. Only a person who holds it picks their own
    /// record.
    WaitingIdNotAllowed(String),
}

impl fmt::Display for SignInRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoName => write!(f, "a sign-in has no name"),
            Self::NameTaken(name) => write!(f, "two sign-ins have the name {name}"),
            Self::IdTaken(id) => write!(f, "the ID {id} is used twice"),
            Self::NobodyHoldsEverything => {
                write!(
                    f,
                    "no sign-in holds the permission {}",
                    Permission::EVERYTHING
                )
            }
            Self::WaitingIdNotAllowed(name) => {
                write!(
                    f,
                    "{name} has a waiting ID, but does not hold the permission {}",
                    Permission::EVERYTHING
                )
            }
        }
    }
}

impl Error for SignInRefusal {}

impl TryFrom<Vec<SignIn>> for SignInList {
    type Error = SignInRefusal;

    fn try_from(sign_ins: Vec<SignIn>) -> Result<Self, Self::Error> {
        let mut names = BTreeSet::new();
        let mut ids = BTreeSet::new();

        for sign_in in &sign_ins {
            let name = comparable(&sign_in.name);

            if name.is_empty() {
                return Err(SignInRefusal::NoName);
            }

            if !names.insert(name) {
                return Err(SignInRefusal::NameTaken(sign_in.name.clone()));
            }
        }

        for id in sign_ins
            .iter()
            .flat_map(|sign_in| [Some(sign_in.id), sign_in.waiting_id()])
            .flatten()
        {
            if !ids.insert(id) {
                return Err(SignInRefusal::IdTaken(id));
            }
        }

        let everything = Permission::EVERYTHING;

        if !sign_ins
            .iter()
            .any(|sign_in| sign_in.permissions.hold(&everything))
        {
            return Err(SignInRefusal::NobodyHoldsEverything);
        }

        if let Some(sign_in) = sign_ins.iter().find(|sign_in| {
            sign_in.waiting_id().is_some() && !sign_in.permissions.hold(&everything)
        }) {
            return Err(SignInRefusal::WaitingIdNotAllowed(sign_in.name.clone()));
        }

        Ok(Self(sign_ins))
    }
}

impl From<SignInList> for Vec<SignIn> {
    fn from(list: SignInList) -> Self {
        list.0
    }
}

impl SignInList {
    /// The sign-ins in the order in which they were added. The list is empty
    /// until someone sets Dispatch-R up.
    pub fn all(&self) -> &[SignIn] {
        &self.0
    }

    /// Finds the sign-in of the person who typed this name on the sign-in page.
    /// Capital letters make no difference. If the name belongs to a shared
    /// computer, the answer is `None`.
    pub fn person_named(&self, name: &str) -> Option<(&SignIn, &PasswordHash)> {
        let name = comparable(name);
        let sign_in = self
            .0
            .iter()
            .find(|sign_in| comparable(&sign_in.name) == name)?;

        match &sign_in.kind {
            SignInKind::Person { password, .. } => Some((sign_in, password)),
            SignInKind::SharedComputer => None,
        }
    }
}

/// Rewrites a name before it is compared with another name. Names match even if
/// they differ in capital letters, in spaces at the start or end, or in how a
/// keyboard sent an accent.
fn comparable(name: &str) -> String {
    name.trim().to_lowercase().nfc().collect()
}

/// Why the file of sign-ins could not be used.
#[derive(Debug)]
#[non_exhaustive]
pub enum SignInFileError {
    /// The file could not be read.
    Unreadable(PathBuf, io::Error),
    /// The file is damaged, or a newer version of Dispatch-R wrote it.
    Damaged(PathBuf, serde_json::Error),
}

impl fmt::Display for SignInFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(file, error) => {
                write!(f, "Dispatch-R cannot read {}: {error}", file.display())
            }
            Self::Damaged(file, error) => {
                write!(f, "{} has a mistake in it: {error}", file.display())
            }
        }
    }
}

impl Error for SignInFileError {}

/// Why a change to the sign-ins was not made. The sign-ins in memory stay as
/// they were.
#[derive(Debug)]
#[non_exhaustive]
pub enum SignInChangeError {
    /// The change breaks a rule.
    Refused(SignInRefusal),
    /// The file could not be written.
    NotWritten(io::Error),
}

impl fmt::Display for SignInChangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(refusal) => write!(f, "{refusal}"),
            Self::NotWritten(error) => write!(f, "the sign-ins could not be saved: {error}"),
        }
    }
}

impl Error for SignInChangeError {}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SignInFile {
    sign_ins: SignInList,
}

/// Keeps the sign-ins in memory and in the data folder.
#[derive(Debug)]
pub struct SignIns {
    file: PathBuf,
    list: RwLock<Arc<SignInList>>,
    one_change_at_a_time: Mutex<()>,
}

impl SignIns {
    /// Reads the sign-ins from the data folder. If the folder has no
    /// `sign-ins.json`, the list is empty.
    ///
    /// # Errors
    ///
    /// Returns an error if the file exists and cannot be used. Never let anyone
    /// set Dispatch-R up after this error, because the install may already have
    /// sign-ins.
    pub fn open(data_folder: &Path) -> Result<Self, SignInFileError> {
        let file = data_folder.join(FILE_NAME);

        let list = match fs::read(&file) {
            Ok(text) => {
                serde_json::from_slice::<SignInFile>(&text)
                    .map_err(|error| SignInFileError::Damaged(file.clone(), error))?
                    .sign_ins
            }
            Err(error) if error.kind() == ErrorKind::NotFound => SignInList::default(),
            Err(error) => return Err(SignInFileError::Unreadable(file, error)),
        };

        Ok(Self {
            file,
            list: RwLock::new(Arc::new(list)),
            one_change_at_a_time: Mutex::new(()),
        })
    }

    /// The sign-ins as they are now. This function never waits for the disk.
    pub fn list(&self) -> Arc<SignInList> {
        Arc::clone(&self.list.read().unwrap_or_else(PoisonError::into_inner))
    }

    /// Changes the sign-ins in the file, and then changes them in memory. This
    /// function waits for the disk, so call it inside `spawn_blocking`.
    ///
    /// # Errors
    ///
    /// Returns an error if the change breaks a rule or if the file could not be
    /// written. If the disk fails at the end of the write, the file may already
    /// hold the change.
    pub fn change(&self, change: impl FnOnce(&mut Vec<SignIn>)) -> Result<(), SignInChangeError> {
        let _turn = self
            .one_change_at_a_time
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        let mut sign_ins = self.list().all().to_vec();
        change(&mut sign_ins);
        let list = SignInList::try_from(sign_ins).map_err(SignInChangeError::Refused)?;

        self.write(&list).map_err(SignInChangeError::NotWritten)?;
        *self.list.write().unwrap_or_else(PoisonError::into_inner) = Arc::new(list);
        Ok(())
    }

    fn write(&self, list: &SignInList) -> io::Result<()> {
        let contents = SignInFile {
            sign_ins: list.clone(),
        };
        let text = serde_json::to_vec_pretty(&contents)?;

        #[cfg(unix)]
        let mut file = private_file(&self.file)?;
        // On Windows, the file gets the permissions of its folder.
        #[cfg(not(unix))]
        let mut file = AtomicWriteFile::open(&self.file)?;

        file.write_all(&text)?;
        file.commit()
    }
}

/// Only the account that runs the server can read the new file.
#[cfg(unix)]
fn private_file(path: &Path) -> io::Result<AtomicWriteFile> {
    use atomic_write_file::unix::OpenOptionsExt;

    let mut options = AtomicWriteFile::options();
    options.preserve_mode(false);
    options.preserve_owner(false);
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}
