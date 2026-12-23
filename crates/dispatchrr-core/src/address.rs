//! DCC locomotive addresses (NMRA S-9.2.1).

use std::fmt;

/// Highest valid short (primary) address.
const SHORT_MAX: u16 = 127;
/// Highest valid long (extended) address. Anything above it is reserved.
const LONG_MAX: u16 = 10_239;

/// A mobile decoder address, either short (1–127) or long (0–10239). Every
/// value is one a decoder can hold, and every short address sorts before every
/// long one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DccAddress(AddressType);

// Private, like the field that holds it: together they keep another crate from
// building an address the constructors would have refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum AddressType {
    Short(u8),
    Long(u16),
}

/// Why a number could not be turned into a [`DccAddress`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DccAddressError {
    /// Address 0. Short address 0 is the broadcast address, and a long 0 is
    /// more likely a missing number than a locomotive.
    /// [`DccAddress::long_zero`] makes long address 0 on purpose.
    Zero,
    /// Above 127 for a short address.
    ShortOutOfRange(u16),
    /// Above 10239 for a long address.
    LongOutOfRange(u16),
}

impl fmt::Display for DccAddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Zero => write!(f, "address 0 is not accepted here"),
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
    ///
    /// # Errors
    ///
    /// [`DccAddressError::Zero`] for 0, and
    /// [`DccAddressError::ShortOutOfRange`] for anything above 127.
    pub fn short(n: u16) -> Result<Self, DccAddressError> {
        if n == 0 {
            return Err(DccAddressError::Zero);
        }

        match u8::try_from(n) {
            Ok(short) if n <= SHORT_MAX => Ok(Self(AddressType::Short(short))),
            _ => Err(DccAddressError::ShortOutOfRange(n)),
        }
    }

    /// Creates a long (extended) address.
    ///
    /// # Errors
    ///
    /// [`DccAddressError::Zero`] for 0, and [`DccAddressError::LongOutOfRange`]
    /// for anything above 10239.
    pub fn long(n: u16) -> Result<Self, DccAddressError> {
        match n {
            0 => Err(DccAddressError::Zero),
            1..=LONG_MAX => Ok(Self(AddressType::Long(n))),
            _ => Err(DccAddressError::LongOutOfRange(n)),
        }
    }

    /// Long address 0. Use it only when a person or a file asks for that
    /// address. For example, a [JMRI](https://www.jmri.org/) roster entry can
    /// have the number 0 and be marked as a long address.
    pub fn long_zero() -> Self {
        Self(AddressType::Long(0))
    }

    /// Makes a short address for 1–127 and a long address for larger numbers.
    /// Some command stations start long addresses at 100, so call
    /// [`DccAddress::short`] or [`DccAddress::long`] when you know the type.
    ///
    /// # Errors
    ///
    /// [`DccAddressError::Zero`] for 0, and [`DccAddressError::LongOutOfRange`]
    /// for anything above 10239.
    pub fn from_number(n: u16) -> Result<Self, DccAddressError> {
        if n <= SHORT_MAX {
            Self::short(n)
        } else {
            Self::long(n)
        }
    }

    /// The numeric address.
    pub fn number(self) -> u16 {
        match self.0 {
            AddressType::Short(n) => u16::from(n),
            AddressType::Long(n) => n,
        }
    }

    /// Whether this is a long (extended) address. Long address 3 and short
    /// address 3 can belong to two locomotives on one layout.
    pub fn is_long(self) -> bool {
        matches!(self.0, AddressType::Long(_))
    }
}

impl fmt::Display for DccAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            AddressType::Short(n) => write!(f, "{n}"),
            AddressType::Long(n) => write!(f, "{n} (long)"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_range() -> Result<(), DccAddressError> {
        assert_eq!(DccAddress::short(0), Err(DccAddressError::Zero));
        assert_eq!(DccAddress::short(3)?.number(), 3);
        assert_eq!(DccAddress::short(127)?.number(), 127);
        assert!(!DccAddress::short(127)?.is_long());
        assert_eq!(
            DccAddress::short(128),
            Err(DccAddressError::ShortOutOfRange(128))
        );
        Ok(())
    }

    #[test]
    fn long_range() -> Result<(), DccAddressError> {
        assert_eq!(DccAddress::long(0), Err(DccAddressError::Zero));
        assert_eq!(DccAddress::long(3)?.number(), 3);
        assert_eq!(DccAddress::long(10_239)?.number(), 10_239);
        assert!(DccAddress::long(3)?.is_long());
        assert_eq!(
            DccAddress::long(10_240),
            Err(DccAddressError::LongOutOfRange(10_240))
        );
        Ok(())
    }

    #[test]
    fn from_number_picks_like_a_throttle() -> Result<(), DccAddressError> {
        assert_eq!(DccAddress::from_number(0), Err(DccAddressError::Zero));
        assert_eq!(DccAddress::from_number(42)?, DccAddress::short(42)?);
        assert_eq!(DccAddress::from_number(127)?, DccAddress::short(127)?);
        assert_eq!(DccAddress::from_number(128)?, DccAddress::long(128)?);
        assert_eq!(DccAddress::from_number(4014)?, DccAddress::long(4014)?);
        assert_eq!(
            DccAddress::from_number(10_240),
            Err(DccAddressError::LongOutOfRange(10_240))
        );
        Ok(())
    }

    #[test]
    fn short_and_long_same_number_are_distinct() -> Result<(), DccAddressError> {
        assert_ne!(DccAddress::short(3)?, DccAddress::long(3)?);
        assert_eq!(
            DccAddress::short(3)?.number(),
            DccAddress::long(3)?.number()
        );
        Ok(())
    }

    #[test]
    fn short_addresses_sort_before_long_ones() -> Result<(), DccAddressError> {
        assert!(DccAddress::short(127)? < DccAddress::long(1)?);
        assert!(DccAddress::short(3)? < DccAddress::short(4)?);
        assert!(DccAddress::long(3)? < DccAddress::long(4)?);
        Ok(())
    }

    #[test]
    fn short_refuses_a_number_too_big_for_one_byte() {
        assert_eq!(
            DccAddress::short(256),
            Err(DccAddressError::ShortOutOfRange(256))
        );
        assert_eq!(
            DccAddress::short(u16::MAX),
            Err(DccAddressError::ShortOutOfRange(u16::MAX))
        );
    }

    #[test]
    fn errors_say_which_number_and_which_range() {
        assert_eq!(
            DccAddressError::Zero.to_string(),
            "address 0 is not accepted here"
        );
        assert_eq!(
            DccAddressError::ShortOutOfRange(128).to_string(),
            "short address 128 is out of range (1-127)"
        );
        assert_eq!(
            DccAddressError::LongOutOfRange(10_240).to_string(),
            "long address 10240 is out of range (1-10239)"
        );
    }

    #[test]
    fn long_zero_is_made_only_on_purpose() {
        let zero = DccAddress::long_zero();
        assert!(zero.is_long());
        assert_eq!(zero.number(), 0);
        assert_eq!(zero.to_string(), "0 (long)");
        assert_eq!(DccAddress::long(0), Err(DccAddressError::Zero));
        assert_eq!(DccAddress::from_number(0), Err(DccAddressError::Zero));
    }

    #[test]
    fn display_marks_a_long_address() -> Result<(), DccAddressError> {
        assert_eq!(DccAddress::short(3)?.to_string(), "3");
        assert_eq!(DccAddress::long(3)?.to_string(), "3 (long)");
        Ok(())
    }
}
