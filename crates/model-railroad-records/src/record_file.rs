//! The checks and helpers shared by the readers of JMRI's XML files.

use std::error::Error;
use std::fmt;
use std::str::Utf8Error;

use roxmltree::{Document, Node, ParsingOptions};

/// Why the contents of one of JMRI's XML files could not be read.
#[derive(Debug)]
pub enum RecordFileError {
    /// The file is not UTF-8 text.
    NotUtf8 {
        /// The file's name, such as `OperationsLocationRoster.xml`.
        file: &'static str,
        /// Where the text stops being UTF-8.
        error: Utf8Error,
    },
    /// The file is not well-formed XML.
    NotXml {
        /// The file's name, such as `OperationsLocationRoster.xml`.
        file: &'static str,
        /// Where and why the XML could not be read.
        error: roxmltree::Error,
    },
    /// The root element is not the one the file should have.
    WrongRoot {
        /// The file's name, such as `OperationsLocationRoster.xml`.
        file: &'static str,
        /// The name of the root element found.
        root: String,
        /// The name of the root element the file should have.
        expected: &'static str,
    },
    /// The file has no list element, such as `locations`.
    MissingList {
        /// The file's name, such as `OperationsLocationRoster.xml`.
        file: &'static str,
        /// The name of the missing list element.
        element: &'static str,
    },
}

impl fmt::Display for RecordFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RecordFileError::NotUtf8 { file, error } => {
                write!(f, "{file} is not UTF-8 text: {error}")
            }
            RecordFileError::NotXml { file, error } => {
                write!(f, "{file} is not well-formed XML: {error}")
            }
            RecordFileError::WrongRoot {
                file,
                root,
                expected,
            } => write!(
                f,
                "{file} should have the root element {expected}, but it has {root}"
            ),
            RecordFileError::MissingList { file, element } => {
                write!(f, "{file} has no {element} element")
            }
        }
    }
}

impl Error for RecordFileError {}

/// The name of one of JMRI's XML files, its root element, and its list element,
/// such as `locations`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RecordFile {
    pub name: &'static str,
    pub root: &'static str,
    pub list: &'static str,
}

impl RecordFile {
    pub(crate) fn operations(name: &'static str, list: &'static str) -> RecordFile {
        RecordFile {
            name,
            root: "operations-config",
            list,
        }
    }
}

/// Checks the contents of `file`, then calls `read` with its list element.
pub(crate) fn read_list<T>(
    contents: &[u8],
    file: RecordFile,
    read: impl FnOnce(Node<'_, '_>) -> T,
) -> Result<T, RecordFileError> {
    let name = file.name;
    let text = std::str::from_utf8(contents)
        .map_err(|error| RecordFileError::NotUtf8 { file: name, error })?;
    // JMRI's XML files may have a document type line, which roxmltree refuses
    // by default.
    let options = ParsingOptions {
        allow_dtd: true,
        ..ParsingOptions::default()
    };
    let document = Document::parse_with_options(text, options)
        .map_err(|error| RecordFileError::NotXml { file: name, error })?;
    let root = document.root_element();

    if root.tag_name().name() != file.root {
        return Err(RecordFileError::WrongRoot {
            file: name,
            root: root.tag_name().name().to_owned(),
            expected: file.root,
        });
    }

    let Some(list) = children(root, file.list).next() else {
        return Err(RecordFileError::MissingList {
            file: name,
            element: file.list,
        });
    };
    Ok(read(list))
}

pub(crate) fn children<'a, 'input>(
    parent: Node<'a, 'input>,
    name: &'static str,
) -> impl Iterator<Item = Node<'a, 'input>> {
    parent
        .children()
        .filter(move |child| child.has_tag_name(name))
}

pub(crate) fn attribute_or_empty(node: Node<'_, '_>, attribute: &str) -> String {
    node.attribute(attribute).unwrap_or_default().to_owned()
}

pub(crate) fn attribute_or_none(node: Node<'_, '_>, attribute: &str) -> Option<String> {
    node.attribute(attribute)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

pub(crate) fn length(node: Node<'_, '_>) -> Option<u32> {
    node.attribute("length")
        .and_then(|length| length.parse().ok())
}
