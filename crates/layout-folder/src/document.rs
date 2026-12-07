//! A file kept whole: its original bytes, an index of its elements, and where each attribute
//! value sits in those bytes.
//!
//! The tokenizer is xmlparser, whose tokens carry the byte span of every name and value. The
//! index is built from those spans and the bytes are never written out again, which is what
//! keeps every other byte as it was.

use std::borrow::Cow;
use std::collections::HashSet;
use std::fmt;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};

use quick_xml::escape::unescape;
use xmlparser::{ElementEnd, Token, Tokenizer};

use crate::error::Error;

/// The stamp the next parsed document takes, so that an id is known by the document it came
/// from.
static NEXT_STAMP: AtomicU64 = AtomicU64::new(1);

/// An element of one document, by its place in document order. A document refuses an id that
/// came from another document.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ElementId {
    /// The stamp of the document it came from.
    stamp: u64,
    index: usize,
}

impl fmt::Debug for ElementId {
    /// Shows the place in document order only: the stamp differs from run to run.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ElementId").field(&self.index).finish()
    }
}

/// One attribute as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawAttribute<'a> {
    /// The attribute's name.
    pub name: &'a str,
    /// The value between its quotes, entities as written.
    pub raw: &'a str,
    /// Where the value is in the document's bytes.
    pub range: Range<usize>,
}

/// An attribute's place in the bytes.
#[derive(Debug)]
struct Attr {
    name: Range<usize>,
    /// The value without its quotes.
    value: Range<usize>,
    quote: u8,
}

/// One start tag or empty-element tag, and what is known about its content.
#[derive(Debug)]
struct Element {
    name: Range<usize>,
    parent: Option<usize>,
    children: Vec<ElementId>,
    attrs: Vec<Attr>,
    /// Where a new attribute goes: just after the last one, or after the name.
    insert_at: usize,
    /// The bytes between the start tag and the end tag; empty for an empty-element tag.
    content: Range<usize>,
}

/// A file kept whole, with an index of its elements.
#[derive(Debug)]
pub struct Document {
    name: String,
    stamp: u64,
    text: String,
    /// Every start tag and empty-element tag, in document order. The first is the root.
    elements: Vec<Element>,
}

/// A change to one attribute: the element, the attribute's name and its new value.
pub type Change<'a> = (ElementId, &'a str, &'a str);

/// A change worked out: the bytes it replaces, which are none for an attribute that is added,
/// and what goes there.
struct Edit {
    range: Range<usize>,
    replacement: String,
}

impl Document {
    /// Indexes `bytes`, which are kept exactly as given. `name` is how errors name the file.
    ///
    /// The text has to be UTF-8 and xmlparser has to read it as an XML document: it checks
    /// names, attributes and their quotes, comments, processing instructions, references and
    /// the structure around the root element, including that there is no second root and no
    /// text outside it. On top of that, an attribute may not be given twice in one tag, every
    /// closing tag has to name the element it closes, and there has to be a root element. It is
    /// not a validator: nothing is checked against the document type, whose declarations are not
    /// interpreted, so an entity defined there is reported only when an attribute that uses it is
    /// read.
    ///
    /// # Errors
    /// Returns an error if the bytes are not UTF-8 or the text fails those checks.
    pub fn parse(name: &str, bytes: Vec<u8>) -> Result<Self, Error> {
        let text = String::from_utf8(bytes).map_err(|_| Error::NotUtf8 {
            file: name.to_string(),
        })?;
        let stamp = NEXT_STAMP.fetch_add(1, Ordering::Relaxed);
        let elements = scan(&text, stamp).map_err(|(offset, reason)| Error::Malformed {
            file: name.to_string(),
            offset,
            reason,
        })?;
        Ok(Self {
            name: name.to_string(),
            stamp,
            text,
            elements,
        })
    }

    /// How errors name this file.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Every byte of the file, as read.
    pub fn as_bytes(&self) -> &[u8] {
        self.text.as_bytes()
    }

    /// The root element, which every document has.
    pub fn root(&self) -> ElementId {
        ElementId {
            stamp: self.stamp,
            index: 0,
        }
    }

    /// The element, unless the id came from another document.
    fn element(&self, id: ElementId) -> Option<&Element> {
        if id.stamp != self.stamp {
            return None;
        }
        self.elements.get(id.index)
    }

    fn id(&self, index: usize) -> ElementId {
        ElementId {
            stamp: self.stamp,
            index,
        }
    }

    /// The text at `range`, an error if it is not a place in the text. The ranges come from
    /// the tokenizer's spans of this very text, so it is one only if the index has a bug.
    fn slice(&self, range: &Range<usize>) -> Result<&str, Error> {
        self.text.get(range.clone()).ok_or_else(|| {
            self.malformed(
                range.start,
                "the index holds a range that is not in the text",
            )
        })
    }

    /// The element's name, with any prefix; none for an id from another document.
    pub fn element_name(&self, id: ElementId) -> Option<&str> {
        let element = self.element(id)?;
        self.slice(&element.name).ok()
    }

    /// The element it sits in; none for the root.
    pub fn parent(&self, id: ElementId) -> Option<ElementId> {
        self.element(id)?.parent.map(|index| self.id(index))
    }

    /// The elements directly inside it, in document order.
    pub fn children(&self, id: ElementId) -> &[ElementId] {
        self.element(id).map_or(&[], |element| &element.children)
    }

    /// The first element directly inside it with this name.
    pub fn child_named(&self, id: ElementId, name: &str) -> Option<ElementId> {
        self.children_named(id, name).next()
    }

    /// The elements directly inside it with this name, in document order.
    pub fn children_named<'a>(
        &'a self,
        id: ElementId,
        name: &'a str,
    ) -> impl Iterator<Item = ElementId> + 'a {
        let named = move |child: &&ElementId| self.element_name(**child) == Some(name);
        self.children(id).iter().filter(named).copied()
    }

    /// Every attribute of the element as written, in order, known or not.
    pub fn attributes(&self, id: ElementId) -> impl Iterator<Item = RawAttribute<'_>> {
        let attrs = self.element(id).map_or(&[][..], |element| &element.attrs);
        attrs.iter().filter_map(|attr| {
            Some(RawAttribute {
                name: self.slice(&attr.name).ok()?,
                raw: self.slice(&attr.value).ok()?,
                range: attr.value.clone(),
            })
        })
    }

    fn attr<'e>(&self, element: &'e Element, name: &str) -> Option<&'e Attr> {
        let is_it = |attr: &&Attr| self.slice(&attr.name) == Ok(name);
        element.attrs.iter().find(is_it)
    }

    /// An attribute's value with its entities as written.
    pub fn raw_attribute(&self, id: ElementId, name: &str) -> Option<&str> {
        let attr = self.attr(self.element(id)?, name)?;
        self.slice(&attr.value).ok()
    }

    /// An attribute's value with its entities resolved.
    ///
    /// # Errors
    /// Returns an error if the value holds an entity that is not defined.
    pub fn attribute(&self, id: ElementId, name: &str) -> Result<Option<Cow<'_, str>>, Error> {
        let Some(attr) = self
            .element(id)
            .and_then(|element| self.attr(element, name))
        else {
            return Ok(None);
        };
        self.decode(self.slice(&attr.value)?, attr.value.start)
            .map(Some)
    }

    /// Where an attribute's value is in the document's bytes, between its quotes.
    pub fn attribute_range(&self, id: ElementId, name: &str) -> Option<Range<usize>> {
        let attr = self.attr(self.element(id)?, name)?;
        Some(attr.value.clone())
    }

    /// The text of an element that holds only text; none if it has child elements or no text.
    ///
    /// # Errors
    /// Returns an error if the text holds an entity that is not defined, a comment or a
    /// CDATA section.
    pub fn text(&self, id: ElementId) -> Result<Option<Cow<'_, str>>, Error> {
        let Some(element) = self.element(id) else {
            return Ok(None);
        };
        if !element.children.is_empty() {
            return Ok(None);
        }
        let raw = self.slice(&element.content)?;
        if raw.is_empty() {
            return Ok(None);
        }
        if raw.contains('<') {
            return Err(self.malformed(
                element.content.start,
                "its text holds a comment or a CDATA section, which this reader does not decode",
            ));
        }
        self.decode(raw, element.content.start).map(Some)
    }

    fn decode<'a>(&self, raw: &'a str, offset: usize) -> Result<Cow<'a, str>, Error> {
        unescape(raw).map_err(|problem| self.malformed(offset, &problem.to_string()))
    }

    fn malformed(&self, offset: usize, reason: &str) -> Error {
        Error::Malformed {
            file: self.name.clone(),
            offset: Some(offset),
            reason: reason.to_string(),
        }
    }

    /// The document's bytes with the attribute values in `changes` replaced, in one pass; the
    /// document is unchanged.
    ///
    /// A new value is escaped for the quote its attribute already uses. An attribute the
    /// element does not have is added, double-quoted, after its last one, in the order the
    /// changes are given. Setting the value an attribute already has leaves its bytes as they
    /// are. No bytes but those of the changed values, and the added attributes, differ.
    ///
    /// # Errors
    /// Returns an error if an element is not in this document (it may be from another one),
    /// a name is not an XML name, a value holds a character XML cannot carry, an old value
    /// cannot be read, or two changes name the same attribute of the same element. Then
    /// nothing is changed.
    pub fn set_attributes(&self, changes: &[Change<'_>]) -> Result<Vec<u8>, Error> {
        let mut seen = HashSet::with_capacity(changes.len());
        let mut edits = Vec::with_capacity(changes.len());
        for &(id, name, value) in changes {
            if !seen.insert((id, name)) {
                return Err(Error::DuplicateChange {
                    attribute: name.to_string(),
                });
            }
            edits.extend(self.edit(id, name, value)?);
        }
        // The sort keeps the given order of additions to one element, which share a place.
        edits.sort_by_key(|edit| edit.range.start);
        let mut out = String::with_capacity(self.text.len());
        let mut done = 0;
        for edit in &edits {
            out.push_str(self.slice(&(done..edit.range.start))?);
            out.push_str(&edit.replacement);
            done = edit.range.end;
        }
        out.push_str(self.slice(&(done..self.text.len()))?);
        Ok(out.into_bytes())
    }

    /// What one change does to the bytes; nothing when the value is already the new one.
    fn edit(&self, id: ElementId, name: &str, value: &str) -> Result<Option<Edit>, Error> {
        let element = self.element(id).ok_or(Error::NoSuchElement)?;
        if !is_name(name) {
            return Err(Error::BadAttributeName {
                name: name.to_string(),
            });
        }
        if value.chars().any(|c| !is_xml_char(c)) {
            return Err(Error::BadNewValue {
                attribute: name.to_string(),
            });
        }
        let Some(attr) = self.attr(element, name) else {
            return Ok(Some(Edit {
                range: element.insert_at..element.insert_at,
                replacement: format!(" {name}=\"{}\"", escape(value, b'"')),
            }));
        };
        if self.attribute(id, name)?.as_deref() == Some(value) {
            return Ok(None);
        }
        Ok(Some(Edit {
            range: attr.value.clone(),
            replacement: escape(value, attr.quote),
        }))
    }
}

/// Whether XML 1.0 allows the character in a document.
fn is_xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..)
}

/// Whether `name` can be written as an attribute name: xmlparser reads it back unchanged from a
/// tag that holds only that attribute, so a file written with it can be read again. A name
/// with an empty prefix (`:x`) is refused too, as XML namespaces require.
fn is_name(name: &str) -> bool {
    if name.starts_with(':') {
        return false;
    }
    let tag = format!("<a {name}=\"\"/>");
    let mut tokens = Tokenizer::from(tag.as_str());
    let Some(Ok(Token::ElementStart { .. })) = tokens.next() else {
        return false;
    };
    let Some(Ok(Token::Attribute { prefix, local, .. })) = tokens.next() else {
        return false;
    };
    let read = if prefix.is_empty() {
        local.as_str().to_owned()
    } else {
        format!("{}:{}", prefix.as_str(), local.as_str())
    };
    read == name
}

/// Escapes `value` for an attribute written with `quote`. Line breaks and tabs become
/// character references, because a parser would turn them into spaces otherwise.
fn escape(value: &str, quote: u8) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '"' if quote == b'"' => out.push_str("&quot;"),
            '\'' if quote == b'\'' => out.push_str("&apos;"),
            '\t' => out.push_str("&#9;"),
            '\n' => out.push_str("&#10;"),
            '\r' => out.push_str("&#13;"),
            other => out.push(other),
        }
    }
    out
}

/// A problem found while indexing: the byte it was found at, when known, and what is wrong.
type ScanError = (Option<usize>, String);

/// The byte a tokenizer error's line and column (in characters, from 1) stand for.
fn byte_offset(text: &str, position: xmlparser::TextPos) -> Option<usize> {
    let line_start = if position.row <= 1 {
        0
    } else {
        let newlines = text
            .match_indices('\n')
            .nth(usize::try_from(position.row - 2).ok()?);
        newlines?.0 + 1
    };
    let skip = usize::try_from(position.col.saturating_sub(1)).ok()?;
    let line = text.get(line_start..)?;
    let within = line
        .char_indices()
        .nth(skip)
        .map_or(line.len(), |(at, _)| at);
    Some(line_start + within)
}

/// Whether a closing tag with this prefix and local name closes the element called `name`.
fn closes(name: &str, prefix: &str, local: &str) -> bool {
    if prefix.is_empty() {
        return name == local;
    }
    name.strip_prefix(prefix)
        .and_then(|rest| rest.strip_prefix(':'))
        == Some(local)
}

/// The index being built from the tokens of a text.
struct Scanner<'a> {
    text: &'a str,
    stamp: u64,
    elements: Vec<Element>,
    /// The elements that are open. The tag being read is the last element, open or not.
    open: Vec<usize>,
}

impl Scanner<'_> {
    /// The tag being read.
    fn tag(&mut self) -> Result<&mut Element, ScanError> {
        self.elements
            .last_mut()
            .ok_or((None, "a tag's part comes before the tag".to_string()))
    }

    fn start(&mut self, span: xmlparser::StrSpan<'_>) {
        let parent = self.open.last().copied();
        let index = self.elements.len();
        let id = ElementId {
            stamp: self.stamp,
            index,
        };
        if let Some(parent) = parent.and_then(|p| self.elements.get_mut(p)) {
            parent.children.push(id);
        }
        let name = span.start() + 1..span.end();
        self.elements.push(Element {
            insert_at: name.end,
            name,
            parent,
            children: Vec::new(),
            attrs: Vec::new(),
            content: span.end()..span.end(),
        });
    }

    fn attribute(
        &mut self,
        local_end: usize,
        value: xmlparser::StrSpan<'_>,
        start: usize,
    ) -> Result<(), ScanError> {
        let text = self.text;
        let quote = value
            .start()
            .checked_sub(1)
            .and_then(|at| text.as_bytes().get(at))
            .copied()
            .ok_or_else(|| (Some(start), "an attribute has no quote".to_string()))?;
        let name = start..local_end;
        let element = self.tag()?;
        let repeated = element
            .attrs
            .iter()
            .any(|other| text.get(other.name.clone()) == text.get(name.clone()));
        if repeated {
            return Err((Some(start), "an attribute is given twice in one tag".into()));
        }
        element.insert_at = value.end() + 1;
        element.attrs.push(Attr {
            name,
            value: value.range(),
            quote,
        });
        Ok(())
    }

    fn end(&mut self, end: ElementEnd<'_>, span: xmlparser::StrSpan<'_>) -> Result<(), ScanError> {
        match end {
            ElementEnd::Open => {
                let tag = self.elements.len().checked_sub(1);
                let tag = tag.ok_or((None, "a tag ends before it starts".to_string()))?;
                self.tag()?.content = span.end()..span.end();
                self.open.push(tag);
            }
            ElementEnd::Empty => {}
            ElementEnd::Close(prefix, local) => {
                self.close(prefix.as_str(), local.as_str(), span)?;
            }
        }
        Ok(())
    }

    /// Closes the innermost open element, which the closing tag has to name.
    fn close(
        &mut self,
        prefix: &str,
        local: &str,
        span: xmlparser::StrSpan<'_>,
    ) -> Result<(), ScanError> {
        let text = self.text;
        let nothing_open = || {
            (
                Some(span.start()),
                "a closing tag with nothing open".to_string(),
            )
        };
        let id = self.open.pop().ok_or_else(nothing_open)?;
        let element = self
            .elements
            .get_mut(id)
            .ok_or((None, "an element is missing".to_string()))?;
        let name = text.get(element.name.clone());
        let name = name.ok_or((None, "an element's name is not in the text".to_string()))?;
        if !closes(name, prefix, local) {
            return Err((
                Some(span.start()),
                "a closing tag does not name the element it closes".into(),
            ));
        }
        element.content.end = span.start();
        Ok(())
    }

    fn token(&mut self, token: Token<'_>) -> Result<(), ScanError> {
        match token {
            Token::ElementStart { span, .. } => {
                self.start(span);
                Ok(())
            }
            Token::Attribute {
                local, value, span, ..
            } => self.attribute(local.end(), value, span.start()),
            Token::ElementEnd { end, span } => self.end(end, span),
            _ => Ok(()),
        }
    }
}

/// Indexes every element of `text`, refusing text that is not one well-formed element tree.
fn scan(text: &str, stamp: u64) -> Result<Vec<Element>, ScanError> {
    let mut scanner = Scanner {
        text,
        stamp,
        elements: Vec::new(),
        open: Vec::new(),
    };
    for token in Tokenizer::from(text) {
        let token =
            token.map_err(|problem| (byte_offset(text, problem.pos()), problem.to_string()))?;
        scanner.token(token)?;
    }
    if !scanner.open.is_empty() {
        return Err((None, "an element is never closed".into()));
    }
    if scanner.elements.is_empty() {
        return Err((None, "there is no root element".into()));
    }
    Ok(scanner.elements)
}
