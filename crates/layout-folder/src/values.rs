//! Reading typed values out of a document's attributes, and checking a file is the kind it
//! should be. Empty attributes are common in JMRI's files and mean "not set".

use std::str::FromStr;

use crate::document::{Document, ElementId};
use crate::error::Error;

/// The root element of every Operations file.
pub(crate) const OPERATIONS_ROOT: &str = "operations-config";

/// The root element, after checking it is named `expected`.
pub(crate) fn expect_root(doc: &Document, expected: &'static str) -> Result<ElementId, Error> {
    let root = doc.root();
    let Some(name) = doc.element_name(root) else {
        return Err(Error::MissingElement {
            file: doc.name().to_string(),
            name: expected,
        });
    };
    if name != expected {
        return Err(Error::WrongRoot {
            file: doc.name().to_string(),
            expected,
            found: name.to_string(),
        });
    }
    Ok(root)
}

/// The child of `parent` called `name`, which every file of the kind has.
pub(crate) fn required_child(
    doc: &Document,
    parent: ElementId,
    name: &'static str,
) -> Result<ElementId, Error> {
    doc.child_named(parent, name)
        .ok_or_else(|| Error::MissingElement {
            file: doc.name().to_string(),
            name,
        })
}

/// An attribute's text with entities resolved; none when it is missing or empty.
pub(crate) fn text(doc: &Document, id: ElementId, name: &str) -> Result<Option<String>, Error> {
    let value = doc.attribute(id, name)?;
    Ok(value.filter(|v| !v.is_empty()).map(String::from))
}

/// An attribute that must be there and not empty.
pub(crate) fn required(doc: &Document, id: ElementId, name: &'static str) -> Result<String, Error> {
    text(doc, id, name)?.ok_or_else(|| Error::MissingAttribute {
        file: doc.name().to_string(),
        element: doc.element_name(id).unwrap_or_default().to_string(),
        attribute: name,
    })
}

/// The error for a value that is not what the attribute should hold.
pub(crate) fn bad_value(doc: &Document, id: ElementId, name: &str, value: &str) -> Error {
    Error::BadValue {
        file: doc.name().to_string(),
        element: doc.element_name(id).unwrap_or_default().to_string(),
        attribute: name.to_string(),
        value: value.to_string(),
    }
}

/// An attribute holding a number; none when it is missing or empty.
pub(crate) fn number<T: FromStr>(
    doc: &Document,
    id: ElementId,
    name: &str,
) -> Result<Option<T>, Error> {
    let Some(value) = text(doc, id, name)? else {
        return Ok(None);
    };
    value
        .parse()
        .map(Some)
        .map_err(|_| bad_value(doc, id, name, &value))
}

/// An attribute holding `true` or `false`; it is false when missing or empty.
pub(crate) fn flag(doc: &Document, id: ElementId, name: &str) -> Result<bool, Error> {
    let Some(value) = text(doc, id, name)? else {
        return Ok(false);
    };
    match value.as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(bad_value(doc, id, name, &value)),
    }
}
