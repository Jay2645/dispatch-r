//! Changes parts of an XML file's text. The rest of the file stays as
//! [JMRI](https://www.jmri.org/) saved it. You pass in the text of a file, and
//! you get the new text back. Your program reads and saves the file.

use std::collections::{BTreeMap, HashSet};
use std::error::Error;
use std::fmt;
use std::ops::Range;

use roxmltree::{Document, Node};

use crate::record_file::parse_xml;

mod entries;

pub use entries::NewElement;

/// Why the changes could not be made.
#[derive(Debug)]
pub enum EditError {
    /// You passed in an element from a different document than the one you are
    /// changing.
    OtherDocument,
    /// The node is not an element. For example, it is a comment or the white
    /// space between two elements.
    NotAnElement,
    /// A tag name or an attribute name has a space, `>`, `=`, or another
    /// character that would add markup to the file.
    BadName(String),
    /// Two of your changes touch the same text. For example, one change sets a
    /// value on an element that another change removes.
    Overlap,
    /// The new text is not well-formed XML. A value with a character that XML
    /// does not allow, such as U+0001, causes this error.
    NotXml(roxmltree::Error),
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EditError::OtherDocument => write!(
                f,
                "an element comes from a different document than the one being changed"
            ),
            EditError::NotAnElement => write!(f, "the node to change is not an element"),
            EditError::BadName(name) => write!(f, "{name:?} cannot be a name in XML"),
            EditError::Overlap => write!(f, "two changes edit the same part of the file"),
            EditError::NotXml(error) => {
                write!(f, "the changed text is not well-formed XML: {error}")
            }
        }
    }
}

impl Error for EditError {}

/// A list of changes to one document. [`Edits::apply`] makes all the changes at
/// once.
#[derive(Debug)]
pub struct Edits<'input> {
    text: &'input str,
    changes: Vec<(Range<usize>, String)>,
    /// The new children of each element, by where the element starts.
    appended: BTreeMap<usize, entries::Appended>,
    /// Where each removed element is.
    removed: Vec<Range<usize>>,
    /// The start of an element, with the name of an attribute that has been
    /// set.
    set: HashSet<(usize, String)>,
}

impl<'input> Edits<'input> {
    /// Starts with no changes. The document must come from [`parse_xml`].
    ///
    /// [`parse_xml`]: crate::parse_xml
    pub fn new(document: &Document<'input>) -> Self {
        Edits {
            text: document.input_text(),
            changes: Vec::new(),
            appended: BTreeMap::new(),
            removed: Vec::new(),
            set: HashSet::new(),
        }
    }

    /// Sets the value of an attribute that has no namespace. If the element
    /// does not have the attribute, the attribute is added.
    ///
    /// # Errors
    ///
    /// If the element comes from a different document, returns
    /// [`EditError::OtherDocument`]. A node that is not an element gives
    /// [`EditError::NotAnElement`], and a `name` that would add markup gives
    /// [`EditError::BadName`]. If the attribute has already been set, returns
    /// [`EditError::Overlap`].
    pub fn set_attribute(
        &mut self,
        element: Node<'_, '_>,
        name: &str,
        value: &str,
    ) -> Result<(), EditError> {
        self.check_element(element)?;
        entries::check_name(name)?;

        // `apply` cannot see a second value for an empty one, because an empty
        // value has no text for two changes to share.
        if !self.set.insert((element.range().start, name.to_owned())) {
            return Err(EditError::Overlap);
        }

        // `Node::attribute_node` would also find `n:name` in another namespace.
        let attribute = element
            .attributes()
            .find(|attribute| attribute.namespace().is_none() && attribute.name() == name);

        let Some(attribute) = attribute else {
            self.add_attribute(element, name, value);
            return Ok(());
        };

        // A file can write one character in more than one way. For example, `&`
        // may appear as `&#x26;`.
        if attribute.value() == value {
            return Ok(());
        }

        let range = attribute.range_value();
        let quote = self.text_in(0..range.start).chars().next_back();
        let written = escape(value, quote.unwrap_or('"'));
        self.changes.push((range, written));
        Ok(())
    }

    /// The document's text with every change made.
    ///
    /// # Errors
    ///
    /// If two changes touch the same text, returns [`EditError::Overlap`]. If
    /// the new text is not well-formed XML, returns [`EditError::NotXml`].
    pub fn apply(mut self) -> Result<String, EditError> {
        self.add_appended();
        self.add_removed();

        // If you add two things in the same place, they stay in the order you
        // added them.
        self.changes
            .sort_by_key(|(range, _)| (range.start, range.end));

        let mut changed = String::with_capacity(self.text.len());
        let mut done = 0;

        for (range, new_text) in &self.changes {
            let kept = self.text.get(done..range.start).ok_or(EditError::Overlap)?;
            changed.push_str(kept);
            changed.push_str(new_text);
            done = range.end;
        }

        changed.push_str(self.text_in(done..self.text.len()));
        parse_xml(&changed).map_err(EditError::NotXml)?;
        Ok(changed)
    }

    /// Checks that the node is an element of the document you are changing.
    fn check_element(&self, element: Node<'_, '_>) -> Result<(), EditError> {
        if !std::ptr::eq(element.document().input_text(), self.text) {
            return Err(EditError::OtherDocument);
        }

        if !element.is_element() {
            return Err(EditError::NotAnElement);
        }

        Ok(())
    }

    fn add_attribute(&mut self, element: Node<'_, '_>, name: &str, value: &str) {
        let start = element.range().start;
        let after_name = start + 1 + self.tag_name(start).len();
        let at = element
            .attributes()
            .next_back()
            .map_or(after_name, |last| last.range().end);
        self.changes.push((at..at, written_attribute(name, value)));
    }

    /// The tag name exactly as the file writes it. A namespace prefix is part
    /// of it.
    fn tag_name(&self, start: usize) -> &'input str {
        let tag = self.text_in(start + 1..self.text.len());
        let end = tag.find(|letter: char| letter.is_ascii_whitespace() || "/>".contains(letter));
        tag.get(..end.unwrap_or(tag.len())).unwrap_or_default()
    }

    fn text_in(&self, range: Range<usize>) -> &'input str {
        self.text.get(range).unwrap_or_default()
    }
}

/// The text to put in a start tag for a new attribute. It begins with a space.
fn written_attribute(name: &str, value: &str) -> String {
    format!(" {name}=\"{}\"", escape(value, '"'))
}

/// Escapes a value so that it can go between two `quote` marks. An XML reader
/// turns a plain line break or tab into a space. To keep line breaks and tabs,
/// this function writes each one as a character reference, such as `&#xA;`.
fn escape(value: &str, quote: char) -> String {
    let mut written = String::with_capacity(value.len());

    for letter in value.chars() {
        match letter {
            '&' => written.push_str("&amp;"),
            '<' => written.push_str("&lt;"),
            '>' => written.push_str("&gt;"),
            '"' if quote == '"' => written.push_str("&quot;"),
            '\'' if quote == '\'' => written.push_str("&apos;"),
            '\t' => written.push_str("&#x9;"),
            '\n' => written.push_str("&#xA;"),
            '\r' => written.push_str("&#xD;"),
            // JMRI writes an emoji this way.
            '\u{10000}'.. => written.extend(format!("&#x{:x};", u32::from(letter)).chars()),
            _ => written.push(letter),
        }
    }

    written
}
