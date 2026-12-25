//! Permanent IDs. Each thing that Dispatch-R keeps a record of has one.
//!
//! An ID is a TID (<https://atproto.com/specs/tid>). See record 0001, section
//! 5, for why. We write our own type. atproto-record 0.15 needs a newer
//! [Rust](https://www.rust-lang.org/) than this workspace does. atrium-api 0.27
//! and proto-blue-syntax 0.3 would each add a date library to the core.
//! neco-atproto-core 0.4 gives its IDs no order.

use std::fmt::{self, Write as _};
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// The number of characters in the text of an ID.
const LENGTH: u32 = 13;
/// The bits that one character stands for.
const BITS_PER_CHARACTER: u32 = 5;
/// An ID that Dispatch-R makes holds 53 bits of time. The time runs out in the
/// year 2255.
const TIME_LIMIT: u64 = 1 << 53;
/// The number of characters that are digits, 2 to 7. The letters follow them.
const DIGIT_CHARACTERS: u8 = 6;
/// The number of bits after the time. They hold a random number. If two devices
/// make an ID at the same moment, the numbers will probably differ.
const CLOCK_ID_BITS: u32 = 10;

/// A permanent ID. IDs from one maker, and their text, sort in the order in
/// which the maker made them. If a computer's clock is set back and a new maker
/// is started, a new ID can sort before an old one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PermanentId(u64);

/// Why a permanent ID could not be read or made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PermanentIdError {
    /// The text could not be read as a permanent ID.
    NotAnId,
    /// The time is later than an ID can hold.
    TimeOutOfRange,
}

impl fmt::Display for PermanentIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAnId => write!(f, "the text could not be read as a permanent ID"),
            Self::TimeOutOfRange => write!(f, "the time is later than a permanent ID can hold"),
        }
    }
}

impl std::error::Error for PermanentIdError {}

impl FromStr for PermanentId {
    type Err = PermanentIdError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // The first character holds 4 bits. Each of the other 12 characters
        // holds 5 bits. Together they fill a `u64`.
        let first_fits = text
            .bytes()
            .next()
            .and_then(digit_of)
            .is_some_and(|digit| digit < 16);

        if text.len() != LENGTH as usize || !first_fits {
            return Err(PermanentIdError::NotAnId);
        }

        text.bytes()
            .try_fold(0, |bits, character| {
                let digit = digit_of(character)?;
                Some((bits << BITS_PER_CHARACTER) | u64::from(digit))
            })
            .map(Self)
            .ok_or(PermanentIdError::NotAnId)
    }
}

/// Each character in the text of an ID stands for a number. If you sort IDs by
/// their text, they come out in the same order as if you sorted them by their
/// numbers.
fn digit_of(character: u8) -> Option<u8> {
    match character {
        b'2'..=b'7' => Some(character - b'2'),
        b'a'..=b'z' => Some(character - b'a' + DIGIT_CHARACTERS),
        _ => None,
    }
}

impl TryFrom<String> for PermanentId {
    type Error = PermanentIdError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl fmt::Display for PermanentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for place in (0..LENGTH).rev() {
            let digit = ((self.0 >> (place * BITS_PER_CHARACTER)) & 0x1F) as u8;

            let first = if digit < DIGIT_CHARACTERS {
                b'2'
            } else {
                b'a' - DIGIT_CHARACTERS
            };

            f.write_char(char::from(first + digit))?;
        }

        Ok(())
    }
}

impl From<PermanentId> for String {
    fn from(id: PermanentId) -> Self {
        id.to_string()
    }
}

/// Makes permanent IDs. Each new ID sorts after the IDs that this maker has
/// already made. The caller reads the clock and picks the random number.
#[derive(Debug)]
pub struct PermanentIdMaker {
    clock_id: u64,
    earliest_next_time: u64,
}

impl PermanentIdMaker {
    /// Starts a maker. Keep one maker and make every ID with it. Pass a new
    /// random number each time you start one. If two devices make an ID at the
    /// same moment, their numbers will probably keep the IDs apart.
    pub fn new(random: u16) -> Self {
        Self {
            clock_id: u64::from(random) % (1 << CLOCK_ID_BITS),
            earliest_next_time: 0,
        }
    }

    /// Makes an ID from the time, in microseconds since 1970. If the clock is
    /// not past the time of the last ID, the new ID gets that time plus one
    /// microsecond.
    ///
    /// # Errors
    ///
    /// [`PermanentIdError::TimeOutOfRange`] for a time past the year 2255.
    pub fn make(&mut self, now_micros: u64) -> Result<PermanentId, PermanentIdError> {
        let time = now_micros.max(self.earliest_next_time);

        if time >= TIME_LIMIT {
            return Err(PermanentIdError::TimeOutOfRange);
        }

        self.earliest_next_time = time + 1;
        Ok(PermanentId((time << CLOCK_ID_BITS) | self.clock_id))
    }
}
