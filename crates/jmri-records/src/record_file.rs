//! The checks and helpers shared by the readers of
//! [JMRI](https://www.jmri.org/)'s XML files.

use std::error::Error;
use std::fmt;
use std::str::Utf8Error;

use roxmltree::{Document, Node, ParsingOptions};

pub(crate) const OPERATIONS_ROOT: &str = "operations-config";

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
    /// The root element shows that this is another type of file.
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

/// Reads XML text into a tree. Use the tree to find the elements you pass to
/// [`Edits`].
///
/// # Errors
///
/// Returns [`roxmltree::Error`] if the text is not well-formed XML.
///
/// [`Edits`]: crate::Edits
pub fn parse_xml(text: &str) -> Result<Document<'_>, roxmltree::Error> {
    // JMRI's XML files may have a document type line, which roxmltree refuses
    // by default.
    let options = ParsingOptions {
        allow_dtd: true,
        ..ParsingOptions::default()
    };
    Document::parse_with_options(text, options)
}

/// The name of a JMRI file and the elements it must have.
pub(crate) struct RecordFile {
    pub(crate) name: &'static str,
    pub(crate) root: &'static str,
    pub(crate) list: &'static str,
}

impl RecordFile {
    pub(crate) fn parse<'input>(
        &self,
        contents: &'input [u8],
    ) -> Result<Document<'input>, RecordFileError> {
        let file = self.name;
        let text = std::str::from_utf8(contents)
            .map_err(|error| RecordFileError::NotUtf8 { file, error })?;

        parse_xml(text).map_err(|error| RecordFileError::NotXml { file, error })
    }

    pub(crate) fn find_list<'a, 'input>(
        &self,
        document: &'a Document<'input>,
    ) -> Result<Node<'a, 'input>, RecordFileError> {
        let root = document.root_element();

        if !root.has_tag_name(self.root) {
            return Err(RecordFileError::WrongRoot {
                file: self.name,
                root: root.tag_name().name().to_owned(),
                expected: self.root,
            });
        }

        children(root, self.list)
            .next()
            .ok_or(RecordFileError::MissingList {
                file: self.name,
                element: self.list,
            })
    }
}

pub(crate) fn children<'a, 'input>(
    parent: Node<'a, 'input>,
    name: &'static str,
) -> impl Iterator<Item = Node<'a, 'input>> {
    parent
        .children()
        .filter(move |child| child.has_tag_name(name))
}

pub(crate) fn text_or_empty(element: Node<'_, '_>, attribute: &str) -> String {
    element.attribute(attribute).unwrap_or_default().to_owned()
}

pub(crate) fn whole_number(element: Node<'_, '_>, attribute: &str) -> Option<u32> {
    element.attribute(attribute)?.parse().ok()
}

/// JMRI writes some attributes only if they are true. The function returns the
/// value to write for one of them.
pub(crate) fn flag(set: bool) -> &'static str {
    if set { "true" } else { "" }
}

pub(crate) fn is_true(element: Node<'_, '_>, attribute: &str) -> bool {
    element.attribute(attribute) == Some("true")
}
