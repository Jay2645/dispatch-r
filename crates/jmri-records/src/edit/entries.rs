//! Adds and removes whole elements, such as one car in a list of cars.

use std::ops::{Range, RangeInclusive};

use roxmltree::Node;

use super::{EditError, Edits, written_attribute};

/// An element to add. Its attributes are written in the order you list them.
#[derive(Debug, Clone, Copy)]
pub struct NewElement<'a> {
    /// The tag name, such as `car`.
    pub name: &'a str,
    /// Each attribute's name and value. Write the value as plain text, and it
    /// is escaped for you.
    pub attributes: &'a [(&'a str, &'a str)],
}

impl NewElement<'_> {
    fn text(&self) -> String {
        let mut text = format!("<{}", self.name);

        text.extend(
            self.attributes
                .iter()
                .map(|(name, value)| written_attribute(name, value)),
        );
        text.push_str(" />");
        text
    }
}

/// If an element is the first thing on its line, this is the line break and
/// indentation before it.
struct OwnLine<'a> {
    /// The position of the line break before the element.
    line_break_at: usize,
    /// The line break and the indentation, such as `"\n    "`.
    lead: &'a str,
}

/// The new children of one element, with the text to write around them.
#[derive(Debug)]
pub(super) struct Appended {
    range: Range<usize>,
    opening: String,
    children: String,
    closing: String,
}

impl<'input> Edits<'input> {
    /// Adds an element before another element. If the other element is the
    /// first thing on its line, the new element gets a line of its own.
    ///
    /// # Errors
    ///
    /// If `sibling` comes from a different document, returns
    /// [`EditError::OtherDocument`]. If `sibling` is not an element, returns
    /// [`EditError::NotAnElement`]. If a tag name or an attribute name in
    /// `element` would add markup, returns [`EditError::BadName`].
    pub fn insert_before(
        &mut self,
        sibling: Node<'_, '_>,
        element: &NewElement<'_>,
    ) -> Result<(), EditError> {
        self.check_element(sibling)?;
        check_names(element)?;
        let start = sibling.range().start;

        let Some(line) = self.own_line(start) else {
            self.changes.push((start..start, element.text()));
            return Ok(());
        };

        let written = format!("{}{}", line.lead, element.text());
        let at = line.line_break_at;
        self.changes.push((at..at, written));
        Ok(())
    }

    /// Adds an element as the last child of `parent`. If you add several to one
    /// parent, they stay in the order you added them.
    ///
    /// # Errors
    ///
    /// The method returns `OtherDocument`, `NotAnElement`, and `BadName` in the
    /// same cases as [`Edits::insert_before`].
    pub fn append_child(
        &mut self,
        parent: Node<'_, '_>,
        element: &NewElement<'_>,
    ) -> Result<(), EditError> {
        self.check_element(parent)?;
        check_names(element)?;
        let start = parent.range().start;
        let parent_line = self.own_line(start);
        let child = self.child_text(parent, parent_line.as_ref(), element);
        let lead = parent_line.as_ref().map_or("", |line| line.lead);
        let place = self.place_for_children(parent.range(), lead);
        self.appended
            .entry(start)
            .or_insert(place)
            .children
            .push_str(&child);
        Ok(())
    }

    /// Turns the new children of each parent into one change.
    pub(super) fn add_appended(&mut self) {
        for added in std::mem::take(&mut self.appended).into_values() {
            let text = format!("{}{}{}", added.opening, added.children, added.closing);
            self.changes.push((added.range, text));
        }
    }

    /// Where the new children of an element go. `lead` is the line break and
    /// indentation before the element.
    fn place_for_children(&self, parent: Range<usize>, lead: &str) -> Appended {
        let written = self.text_in(parent.clone());

        if let Some(open_tag) = written.strip_suffix("/>") {
            let slash = parent.start + open_tag.trim_end().len();
            let name = self.tag_name(parent.start);
            return Appended {
                range: slash..parent.end,
                opening: ">".to_owned(),
                children: String::new(),
                closing: format!("{lead}</{name}>"),
            };
        }

        let close = parent.start + written.rfind("</").unwrap_or(written.len());

        let (at, closing) = match self.own_line(close) {
            Some(close_line) => (close_line.line_break_at, ""),
            // If `parent` starts a line, the end tag moves to a line of its
            // own.
            None => (close, lead),
        };

        Appended {
            range: at..at,
            opening: String::new(),
            children: String::new(),
            closing: closing.to_owned(),
        }
    }

    /// Removes an element. If the element is alone on its line, the line break
    /// before it is removed too.
    ///
    /// # Errors
    ///
    /// If `element` comes from a different document, returns
    /// [`EditError::OtherDocument`]. If the node is not an element, returns
    /// [`EditError::NotAnElement`]. If another change touches the removed text,
    /// [`Edits::apply`] returns [`EditError::Overlap`].
    pub fn remove(&mut self, element: Node<'_, '_>) -> Result<(), EditError> {
        self.check_element(element)?;
        self.removed.push(element.range());
        Ok(())
    }

    /// Turns the removed elements into changes. If two of them have only spaces
    /// between them and nothing is added there, they leave as one piece.
    pub(super) fn add_removed(&mut self) {
        let mut removed = std::mem::take(&mut self.removed);
        removed.sort_by_key(|range| range.start);
        removed.dedup_by(|next, kept| {
            let joins = next.start >= kept.end
                && self.only_spaces(kept.end..next.start)
                && !self.changes_between(kept.end..=next.start);

            if joins {
                kept.end = next.end;
            }

            joins
        });

        for range in removed {
            let after = self.text_in(range.end..self.text.len());
            let ends_its_line = after.is_empty() || after.starts_with(['\r', '\n']);
            let start = self
                .own_line(range.start)
                .filter(|_| ends_its_line)
                .map_or(range.start, |line| line.line_break_at);
            self.changes.push((start..range.end, String::new()));
        }
    }

    fn changes_between(&self, places: RangeInclusive<usize>) -> bool {
        self.changes
            .iter()
            .any(|(range, _)| places.contains(&range.start))
    }

    fn only_spaces(&self, range: Range<usize>) -> bool {
        self.text_in(range)
            .chars()
            .all(|letter| letter == ' ' || letter == '\t')
    }

    /// If the last child starts a line, the new element gets a line with the
    /// same indentation. If not, and `parent` starts a line, the new element
    /// goes one level deeper. If neither one does, it gets no line break.
    fn child_text(
        &self,
        parent: Node<'_, '_>,
        parent_line: Option<&OwnLine<'_>>,
        element: &NewElement<'_>,
    ) -> String {
        let last_child = parent.children().rfind(Node::is_element);

        if let Some(line) = last_child.and_then(|child| self.own_line(child.range().start)) {
            return format!("{}{}", line.lead, element.text());
        }

        let Some(line) = parent_line else {
            return element.text();
        };

        // [JMRI](https://www.jmri.org/) indents each level by two spaces.
        format!("{}  {}", line.lead, element.text())
    }

    fn own_line(&self, start: usize) -> Option<OwnLine<'input>> {
        let before = self.text_in(0..start);
        let newline = before.rfind('\n')?;
        let indent = before.get(newline + 1..)?;

        if !indent.chars().all(|letter| letter == ' ' || letter == '\t') {
            return None;
        }

        let windows = before.get(..newline)?.ends_with('\r');
        let line_break_at = if windows { newline - 1 } else { newline };
        let lead = before.get(line_break_at..)?;
        Some(OwnLine {
            line_break_at,
            lead,
        })
    }
}

fn check_names(element: &NewElement<'_>) -> Result<(), EditError> {
    check_name(element.name)?;

    for (name, _) in element.attributes {
        check_name(name)?;
    }

    Ok(())
}

/// Refuses a name that would add markup. Some of those names still give
/// well-formed XML. This function refuses them before they go into the file.
pub(super) fn check_name(name: &str) -> Result<(), EditError> {
    let splits = |letter: char| letter.is_whitespace() || "<>/=\"'".contains(letter);

    // A name that starts with `!` or `?` can start a comment or an instruction.
    if name.is_empty() || name.starts_with(['!', '?']) || name.contains(splits) {
        return Err(EditError::BadName(name.to_owned()));
    }

    Ok(())
}
