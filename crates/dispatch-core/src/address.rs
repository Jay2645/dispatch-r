//! DCC locomotive addresses (NMRA S-9.2.1).

use std::fmt;

/// Highest valid short (primary) address.
const SHORT_MAX: u16 = 127;
/// Highest valid long (extended) address. 10240..=10239+ are reserved.
const LONG_MAX: u16 = 10_239;

/// A mobile decoder address.
///
/// Short addresses are 1–127; long addresses are 1–10239. Address 0 is the
/// broadcast address and is not a valid locomotive address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DccAddress {
    Short(u8),
    Long(u16),
}

/// Why a number could not be turned into a [`DccAddress`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DccAddressError {
    /// Address 0 is reserved for broadcast.
    Zero,
    /// Above 127 for a short address.
    ShortOutOfRange(u16),
    /// Above 10239 for a long address.
    LongOutOfRange(u16),
}

impl fmt::Display for DccAddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Zero => write!(f, "address 0 is the broadcast address"),
            Self::ShortOutOfRange(n) => {
                write!(f, "short address {n} is out of range (1-{SHORT_MAX})")
            }
            Self::LongOutOfRange(n) => {
                write!(f, "long address {n} is out of range (1-{LONG_MAX})")
            }
        }
    }
}

impl std::error::Error for DccAddressError {}

impl DccAddress {
    /// Creates a short (primary) address.
    pub fn short(n: u16) -> Result<Self, DccAddressError> {
        if n == 0 {
            return Err(DccAddressError::Zero);
        }
        match u8::try_from(n) {
            Ok(short) if n <= SHORT_MAX => Ok(Self::Short(short)),
            _ => Err(DccAddressError::ShortOutOfRange(n)),
        }
    }

    /// Creates a long (extended) address.
    pub fn long(n: u16) -> Result<Self, DccAddressError> {
        match n {
            0 => Err(DccAddressError::Zero),
            1..=LONG_MAX => Ok(Self::Long(n)),
            _ => Err(DccAddressError::LongOutOfRange(n)),
        }
    }

    /// Picks short or long the way most throttles do: 1–127 is short,
    /// anything larger is long.
    pub fn from_number(n: u16) -> Result<Self, DccAddressError> {
        if n <= SHORT_MAX {
            Self::short(n)
        } else {
            Self::long(n)
        }
    }

    /// The numeric address.
    pub fn number(self) -> u16 {
        match self {
            Self::Short(n) => u16::from(n),
            Self::Long(n) => n,
        }
    }

    pub fn is_long(self) -> bool {
        matches!(self, Self::Long(_))
    }
}

impl fmt::Display for DccAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Short(n) => write!(f, "{n}"),
            Self::Long(n) => write!(f, "{n} (long)"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_range() {
        assert_eq!(DccAddress::short(0), Err(DccAddressError::Zero));
        assert_eq!(DccAddress::short(3), Ok(DccAddress::Short(3)));
        assert_eq!(DccAddress::short(127), Ok(DccAddress::Short(127)));
        assert_eq!(
            DccAddress::short(128),
            Err(DccAddressError::ShortOutOfRange(128))
        );
    }

    #[test]
    fn long_range() {
        assert_eq!(DccAddress::long(3), Ok(DccAddress::Long(3)));
        assert_eq!(DccAddress::long(10_239), Ok(DccAddress::Long(10_239)));
        assert_eq!(
            DccAddress::long(10_240),
            Err(DccAddressError::LongOutOfRange(10_240))
        );
    }

    #[test]
    fn from_number_picks_like_a_throttle() {
        assert_eq!(DccAddress::from_number(42), Ok(DccAddress::Short(42)));
        assert_eq!(DccAddress::from_number(4014), Ok(DccAddress::Long(4014)));
        assert!(DccAddress::from_number(4014).is_ok_and(DccAddress::is_long));
    }

    #[test]
    fn short_and_long_same_number_are_distinct() {
        assert_ne!(DccAddress::Short(3), DccAddress::Long(3));
        assert_eq!(DccAddress::Short(3).number(), DccAddress::Long(3).number());
    }
}
