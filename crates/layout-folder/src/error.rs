//! Why a layout folder, a file or a change is refused.

use std::fmt;

/// Why something in a layout folder could not be read or changed.
///
/// Each message names the file, the value or the key to fix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The folder has neither `profile/profile.properties` nor, without a `profile/` folder,
    /// the top-level `profile.properties` of an older profile.
    NotAProfile,
    /// A location climbs out of the folder it is inside, with `..`.
    LocationOutsideFolder {
        /// The settings key.
        key: String,
        /// The value as stored, with its prefix.
        value: String,
    },
    /// A location is not a form this crate understands.
    LocationNotUnderstood {
        /// The settings key.
        key: String,
        /// The value as stored.
        value: String,
    },
    /// A properties file is not valid.
    BadProperties {
        /// Which settings file: the shared one or a computer's own.
        file: String,
        /// What is wrong.
        reason: String,
    },
    /// A file is not in UTF-8.
    NotUtf8 {
        /// The file.
        file: String,
    },
    /// A file is not well-formed XML.
    Malformed {
        /// The file.
        file: String,
        /// How many bytes into the file the problem is, when known.
        offset: Option<usize>,
        /// What is wrong.
        reason: String,
    },
    /// A file's root element is not the one its kind of file has.
    WrongRoot {
        /// The file.
        file: String,
        /// The root element the file should have.
        expected: &'static str,
        /// The root element it has.
        found: String,
    },
    /// An element every file of this kind has is missing.
    MissingElement {
        /// The file.
        file: String,
        /// The element's name.
        name: &'static str,
    },
    /// An attribute every element of this kind has is missing.
    MissingAttribute {
        /// The file.
        file: String,
        /// The element's name.
        element: String,
        /// The attribute's name.
        attribute: &'static str,
    },
    /// An attribute holds something that is not the number or yes/no value it should be.
    BadValue {
        /// The file.
        file: String,
        /// The element's name.
        element: String,
        /// The attribute's name.
        attribute: String,
        /// The value as written.
        value: String,
    },
    /// A change names an element that is not in the document.
    NoSuchElement,
    /// A new attribute's name is not one XML can carry.
    BadAttributeName {
        /// The name as given.
        name: String,
    },
    /// A new attribute value holds a character that XML cannot carry.
    BadNewValue {
        /// The attribute's name.
        attribute: String,
    },
    /// Two changes name the same attribute of the same element.
    DuplicateChange {
        /// The attribute's name.
        attribute: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAProfile => write!(
                f,
                "this is not a JMRI profile: no profile/profile.properties or older top-level profile.properties"
            ),
            Self::LocationOutsideFolder { key, value } => write!(
                f,
                "{key} is \"{value}\", which climbs out of the folder it is inside"
            ),
            Self::LocationNotUnderstood { key, value } => write!(
                f,
                "{key} is \"{value}\", which is not a location this reader knows"
            ),
            Self::BadProperties { file, reason } => {
                write!(f, "{file} is not a valid properties file: {reason}")
            }
            Self::NotUtf8 { file } => write!(f, "{file} is not UTF-8"),
            Self::Malformed {
                file,
                offset,
                reason,
            } => {
                let at = offset.map_or_else(String::new, |offset| format!(" at byte {offset}"));
                write!(f, "{file} is not well-formed XML{at}: {reason}")
            }
            Self::WrongRoot {
                file,
                expected,
                found,
            } => write!(f, "{file} has root <{found}>, expected <{expected}>"),
            Self::MissingElement { file, name } => write!(f, "{file} has no <{name}> element"),
            Self::MissingAttribute {
                file,
                element,
                attribute,
            } => write!(f, "{file}: a <{element}> has no {attribute} attribute"),
            Self::BadValue {
                file,
                element,
                attribute,
                value,
            } => write!(
                f,
                "{file}: <{element}> {attribute} is \"{value}\", which is not a valid value"
            ),
            Self::NoSuchElement => {
                write!(f, "the change names an element that is not in the document")
            }
            Self::BadAttributeName { name } => {
                write!(f, "\"{name}\" is not a name XML can carry for an attribute")
            }
            Self::BadNewValue { attribute } => write!(
                f,
                "the new value of {attribute} holds a character XML cannot carry"
            ),
            Self::DuplicateChange { attribute } => write!(
                f,
                "two changes name the attribute {attribute} of the same element"
            ),
        }
    }
}

impl std::error::Error for Error {}
