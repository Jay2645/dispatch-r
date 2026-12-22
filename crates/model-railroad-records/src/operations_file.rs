//! The checks and helpers shared by the readers of JMRI's Operations files.

use std::error::Error;
use std::fmt;
use std::str::Utf8Error;

use roxmltree::{Document, Node, ParsingOptions};

/// Why the contents of one of JMRI's Operations files could not be read.
#[derive(Debug)]
pub enum OperationsFileError {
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
    /// The root element is not `operations-config`.
    WrongRoot {
        /// The file's name, such as `OperationsLocationRoster.xml`.
        file: &'static str,
        /// The name of the root element found.
        root: String,
    },
    /// The file does not have the element that holds its list.
    MissingList {
        /// The file's name, such as `OperationsLocationRoster.xml`.
        file: &'static str,
        /// The name of the missing element, such as `locations`.
        element: &'static str,
    },
}

impl fmt::Display for OperationsFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OperationsFileError::NotUtf8 { file, error } => {
                write!(f, "{file} is not UTF-8 text: {error}")
            }
            OperationsFileError::NotXml { file, error } => {
                write!(f, "{file} is not well-formed XML: {error}")
            }
            OperationsFileError::WrongRoot { file, root } => write!(
                f,
                "the file given as {file} is not a JMRI Operations file: \
                 its root element is {root}, not operations-config"
            ),
            OperationsFileError::MissingList { file, element } => write!(
                f,
                "the file given as {file} has no {element} element, \
                 so it is some other Operations file"
            ),
        }
    }
}

impl Error for OperationsFileError {}

/// Checks the contents of the Operations file named `file`, then calls `read`
/// with the element that holds the file's list. The element borrows from the
/// parsed document, so it cannot be returned.
pub(crate) fn read_list<T>(
    contents: &[u8],
    file: &'static str,
    element: &'static str,
    read: impl FnOnce(Node<'_, '_>) -> T,
) -> Result<T, OperationsFileError> {
    let text = std::str::from_utf8(contents)
        .map_err(|error| OperationsFileError::NotUtf8 { file, error })?;
    // JMRI's Operations files have a document type line, which roxmltree
    // refuses by default.
    let options = ParsingOptions {
        allow_dtd: true,
        ..ParsingOptions::default()
    };
    let document = Document::parse_with_options(text, options)
        .map_err(|error| OperationsFileError::NotXml { file, error })?;
    let root = document.root_element();

    if root.tag_name().name() != "operations-config" {
        let root = root.tag_name().name().to_owned();
        return Err(OperationsFileError::WrongRoot { file, root });
    }

    let Some(list) = children(root, element).next() else {
        return Err(OperationsFileError::MissingList { file, element });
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
