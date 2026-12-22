//! The locations and tracks in [JMRI](https://www.jmri.org/)'s
//! `operations/OperationsLocationRoster.xml`.

use roxmltree::Node;

use crate::record_file::{
    OPERATIONS_ROOT, RecordFile, RecordFileError, children, text_or_empty, whole_number,
};

const LOCATION_FILE: RecordFile = RecordFile {
    name: "OperationsLocationRoster.xml",
    root: OPERATIONS_ROOT,
    list: "locations",
};

/// A JMRI location, such as a town on the layout or a room where cars are
/// stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    /// The location's `id` attribute. No two locations in the file share this
    /// number.
    pub id: String,
    /// The name shown in JMRI.
    pub name: String,
    /// The comment typed in JMRI, which may contain simple HTML formatting.
    pub comment: String,
    /// The location's tracks, in the order the file lists them.
    pub tracks: Vec<Track>,
}

/// A track in a JMRI location. Some people also add a track for each box where
/// they store cars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    /// The track's `id` attribute, such as `12s3` for a track of location `12`.
    pub id: String,
    /// The name shown in JMRI.
    pub name: String,
    /// The track type, or `None` if it is missing or is not a type JMRI has.
    pub track_type: Option<TrackType>,
    /// The scale length, in the layout's length unit, or `None` if the file
    /// gives no whole number. Some layouts use a large round number, such as
    /// 10000, to mean "no limit".
    pub length: Option<u32>,
}

/// A track type in JMRI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackType {
    /// Written `Spur`, or `Siding` in older files.
    Spur,
    /// Written `Yard`.
    Yard,
    /// Written `Interchange`.
    Interchange,
    /// Written `Staging`.
    Staging,
}

/// Reads the locations and their tracks from the contents of
/// `operations/OperationsLocationRoster.xml`. A missing ID, name, or comment is
/// read as empty text.
///
/// # Errors
///
/// Returns an error if the contents are not UTF-8, are not well-formed XML,
/// have a root element other than `operations-config`, or have no `locations`
/// element.
pub fn read_locations(contents: &[u8]) -> Result<Vec<Location>, RecordFileError> {
    let document = LOCATION_FILE.parse(contents)?;
    let locations = LOCATION_FILE.find_list(&document)?;
    Ok(children(locations, "location").map(location).collect())
}

fn location(element: Node<'_, '_>) -> Location {
    Location {
        id: text_or_empty(element, "id"),
        name: text_or_empty(element, "name"),
        comment: text_or_empty(element, "comment"),
        tracks: children(element, "track").map(track).collect(),
    }
}

fn track(element: Node<'_, '_>) -> Track {
    Track {
        id: text_or_empty(element, "id"),
        name: text_or_empty(element, "name"),
        track_type: track_type(element),
        length: whole_number(element, "length"),
    }
}

fn track_type(track: Node<'_, '_>) -> Option<TrackType> {
    // Older files have `locType` in place of `trackType`.
    let written = track
        .attribute("trackType")
        .or_else(|| track.attribute("locType"))?;

    match written {
        "Spur" | "Siding" => Some(TrackType::Spur),
        "Yard" => Some(TrackType::Yard),
        "Interchange" => Some(TrackType::Interchange),
        "Staging" => Some(TrackType::Staging),
        _ => None,
    }
}
