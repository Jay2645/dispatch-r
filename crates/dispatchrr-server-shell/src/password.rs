//! This module refuses weak passwords, hashes passwords, and checks them. See
//! record 0011, section 2, for the rules.
//!
//! The [argon2](https://crates.io/crates/argon2) crate makes the hashes.
//! [password-auth](https://crates.io/crates/password-auth) uses argon2 too. If
//! the computer cannot make random numbers, password-auth panics, and this
//! module returns an error.

use std::error::Error;
use std::fmt;
use std::iter;
use std::sync::Arc;
use std::time::Duration;

use argon2::Argon2;
use argon2::password_hash::phc;
use argon2::password_hash::{self, PasswordHasher, PasswordVerifier};
use serde::{Deserialize, Serialize};
use tokio::sync::Semaphore;
use tokio::task::spawn_blocking;
use tokio::time::timeout;
use unicode_normalization::UnicodeNormalization;
use zxcvbn::zxcvbn;

const FEWEST_CHARACTERS: usize = 8;
const MOST_CHARACTERS: usize = 128;

/// If this many guesses are enough to find a password, the password is refused.
const TOO_FEW_GUESSES: u64 = 1_000_000;

/// Each check uses 19 MiB of memory. Without this limit, a flood of sign-ins
/// could use up the memory of a small computer.
const MOST_CHECKS_AT_ONCE: usize = 4;

/// If a check does not get its turn in this time, the person is asked to try
/// again.
const LONGEST_WAIT: Duration = Duration::from_secs(5);

/// The hash of a password. Nobody can get the password back out of it.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PasswordHash(String);

/// The hash stays out of the log.
impl fmt::Debug for PasswordHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PasswordHash(..)")
    }
}

impl TryFrom<String> for PasswordHash {
    type Error = phc::Error;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let parts = phc::PasswordHash::new(&text)?;

        if parts.hash.is_none() {
            return Err(phc::Error::MissingField);
        }

        Ok(Self(text))
    }
}

impl From<PasswordHash> for String {
    fn from(hash: PasswordHash) -> Self {
        hash.0
    }
}

/// Why a password was not hashed or checked.
#[derive(Debug)]
#[non_exhaustive]
pub enum PasswordError {
    /// The new password has fewer than 8 characters.
    TooShort,
    /// The new password has more than 128 characters.
    TooLong,
    /// A million guesses are enough to find the new password.
    EasyToGuess,
    /// Too many other passwords are being checked. The person can try again.
    Busy,
    /// The computer is out of memory, or it cannot make random numbers.
    Failed(Box<dyn Error + Send + Sync>),
}

impl fmt::Display for PasswordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort => {
                write!(
                    f,
                    "the password has fewer than {FEWEST_CHARACTERS} characters"
                )
            }
            Self::TooLong => {
                write!(f, "the password has more than {MOST_CHARACTERS} characters")
            }
            Self::EasyToGuess => write!(f, "the password is easy to guess"),
            Self::Busy => write!(f, "too many passwords are being checked at once"),
            Self::Failed(reason) => write!(f, "the password could not be checked: {reason}"),
        }
    }
}

impl Error for PasswordError {}

/// Hashes and checks only a few passwords at a time.
#[derive(Debug)]
pub struct PasswordChecker {
    turns: Arc<Semaphore>,
    made_up_hash: PasswordHash,
}

impl PasswordChecker {
    /// Makes a checker. The server makes only one checker. If it made two,
    /// twice as many passwords could be checked at once.
    ///
    /// # Errors
    ///
    /// Returns [`PasswordError::Failed`] if the computer is out of memory or
    /// cannot make random numbers.
    pub fn new() -> Result<Self, PasswordError> {
        Ok(Self {
            turns: Arc::new(Semaphore::new(MOST_CHECKS_AT_ONCE)),
            made_up_hash: hash("a made-up password")?,
        })
    }

    /// Returns the hash of a new password. If the password is close to the name
    /// of the sign-in, it is easy to guess and is refused.
    ///
    /// # Errors
    ///
    /// Returns an error if the password is refused or if the hash could not be
    /// made.
    pub async fn hash_new_password(
        &self,
        password: String,
        sign_in_name: String,
    ) -> Result<PasswordHash, PasswordError> {
        self.take_turn(move || {
            let password = same_form(&password);
            refuse_weak_password(&password, &same_form(&sign_in_name))?;
            hash(&password)
        })
        .await
    }

    /// Returns true if the password matches the hash of the sign-in. If no
    /// sign-in has the name that the person typed, pass `None` in place of the
    /// hash. The answer is then `false`.
    ///
    /// # Errors
    ///
    /// Returns [`PasswordError::Busy`] or [`PasswordError::Failed`] if the
    /// password could not be checked.
    pub async fn is_right_password(
        &self,
        password: String,
        hash: Option<PasswordHash>,
    ) -> Result<bool, PasswordError> {
        // If no sign-in has the name, we check the password against a made-up
        // hash. That check takes as long as the check of a real hash. A
        // stranger cannot use the delay to find out which names exist.
        let name_exists = hash.is_some();
        let hash = hash.unwrap_or_else(|| self.made_up_hash.clone());

        let matches = self
            .take_turn(move || matches_hash(&same_form(&password), &hash))
            .await?;
        Ok(matches && name_exists)
    }

    async fn take_turn<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> Result<T, PasswordError> + Send + 'static,
    ) -> Result<T, PasswordError> {
        let turn = timeout(LONGEST_WAIT, Arc::clone(&self.turns).acquire_owned())
            .await
            .map_err(|_elapsed| PasswordError::Busy)?
            .map_err(failed)?;

        // If the browser hangs up, the check still runs to the end and uses its
        // 19 MiB of memory. The check keeps its turn until then.
        spawn_blocking(move || {
            let _turn = turn;
            work()
        })
        .await
        .map_err(failed)?
    }
}

/// Some keyboards send a letter such as `é` as one character, and others send
/// an `e` and an accent. Both spellings must match the same hash.
fn same_form(text: &str) -> String {
    text.nfc().collect()
}

fn refuse_weak_password(password: &str, sign_in_name: &str) -> Result<(), PasswordError> {
    let characters = password.chars().count();

    if characters < FEWEST_CHARACTERS {
        return Err(PasswordError::TooShort);
    }

    if characters > MOST_CHARACTERS {
        return Err(PasswordError::TooLong);
    }

    // zxcvbn does not split a name into words.
    let name_and_words: Vec<&str> = iter::once(sign_in_name)
        .chain(sign_in_name.split(|character: char| !character.is_alphanumeric()))
        .filter(|word| !word.is_empty())
        .collect();

    if zxcvbn(password, &name_and_words).guesses() <= TOO_FEW_GUESSES {
        return Err(PasswordError::EasyToGuess);
    }

    Ok(())
}

fn hash(password: &str) -> Result<PasswordHash, PasswordError> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|hash| PasswordHash(hash.to_string()))
        .map_err(failed)
}

fn matches_hash(password: &str, hash: &PasswordHash) -> Result<bool, PasswordError> {
    match Argon2::default().verify_password(password.as_bytes(), hash.0.as_str()) {
        Ok(()) => Ok(true),
        Err(password_hash::Error::PasswordInvalid) => Ok(false),
        Err(error) => Err(failed(error)),
    }
}

fn failed(error: impl Error + Send + Sync + 'static) -> PasswordError {
    PasswordError::Failed(Box::new(error))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn a_check_that_waits_too_long_is_refused() -> Result<(), Box<dyn Error>> {
        let checker = PasswordChecker::new()?;
        let every_turn = Arc::clone(&checker.turns)
            .acquire_many_owned(u32::try_from(MOST_CHECKS_AT_ONCE)?)
            .await?;

        let answer = checker.is_right_password("any".to_owned(), None).await;
        assert!(matches!(answer, Err(PasswordError::Busy)));

        drop(every_turn);
        assert!(!checker.is_right_password("any".to_owned(), None).await?);

        Ok(())
    }
}
