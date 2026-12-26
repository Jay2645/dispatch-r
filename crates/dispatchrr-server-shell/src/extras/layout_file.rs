//! `layout.json` holds the layout's permanent ID.
//!
//! TODO: record whether the layout is handed over, checked out, or read-only.
//! Until then, Dispatch-R could save to a layout that a person has handed over
//! to another program.

use std::fmt;
use std::path::{Path, PathBuf};

use dispatchrr_core::PermanentId;
use serde::{Deserialize, Serialize};

use crate::layout_access::EXTRAS_FOLDER;

/// This program reads and writes this version of the files in `dispatch-r`.
const FORMAT: u32 = 1;

/// The contents of `layout.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutFile {
    /// The layout always keeps this ID.
    pub id: PermanentId,
    /// The mark of the newest save.
    pub save_mark: SaveMark,
}

/// Each save gets a new random mark. If two copies of a layout have different
/// marks, something was saved in one of them after the copy was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveMark(#[serde(with = "hex::serde")] pub [u8; 16]);

/// The reason that `layout.json` could not be used.
#[derive(Debug)]
#[non_exhaustive]
pub enum LayoutFileError {
    /// The format number that a different version of Dispatch-R wrote.
    OtherFormat(u32),
    /// The contents could not be read or written as JSON.
    Json(serde_json::Error),
}

#[derive(Deserialize)]
struct FormatOnly {
    format: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    format: u32,
    id: PermanentId,
    save_mark: SaveMark,
}

impl LayoutFile {
    /// Returns the path of `layout.json` inside the layout's folder.
    pub fn path() -> PathBuf {
        Path::new(EXTRAS_FOLDER).join("layout.json")
    }

    /// Reads the contents of `layout.json`.
    ///
    /// # Errors
    ///
    /// Returns [`LayoutFileError::OtherFormat`] if another version of
    /// Dispatch-R wrote the file in another format. The caller can then still
    /// open the layout, but must not save anything. Returns
    /// [`LayoutFileError::Json`] if the contents cannot be read.
    pub fn read(contents: &[u8]) -> Result<Self, LayoutFileError> {
        // A different format may have other fields. This program first reads
        // only the format number.
        let FormatOnly { format } =
            serde_json::from_slice(contents).map_err(LayoutFileError::Json)?;

        if format != FORMAT {
            return Err(LayoutFileError::OtherFormat(format));
        }

        let Written { id, save_mark, .. } =
            serde_json::from_slice(contents).map_err(LayoutFileError::Json)?;
        Ok(Self { id, save_mark })
    }

    /// Returns the new contents of `layout.json`.
    ///
    /// # Errors
    ///
    /// Returns [`LayoutFileError::Json`] if the JSON cannot be written.
    pub fn to_json(self) -> Result<Vec<u8>, LayoutFileError> {
        let written = Written {
            format: FORMAT,
            id: self.id,
            save_mark: self.save_mark,
        };
        let mut json = serde_json::to_vec_pretty(&written).map_err(LayoutFileError::Json)?;
        json.push(b'\n');
        Ok(json)
    }
}

impl fmt::Display for LayoutFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OtherFormat(format) => write!(
                f,
                "layout.json has format {format}. This program reads format {FORMAT}"
            ),
            Self::Json(error) => write!(f, "layout.json could not be read or written: {error}"),
        }
    }
}

impl std::error::Error for LayoutFileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::OtherFormat(_) => None,
            Self::Json(error) => Some(error),
        }
    }
}
