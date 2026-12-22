//! The entries in [JMRI](https://www.jmri.org/)'s `roster.xml`.

use roxmltree::Node;

use crate::record_file::{RecordFile, RecordFileError, children, text_or_empty};

const ROSTER_FILE: RecordFile = RecordFile {
    name: "roster.xml",
    root: "roster-config",
    list: "roster",
};

/// What JMRI writes in `roster.xml` for each line break in a comment.
const LINE_BREAK: &str = "<?p?>";

/// A locomotive in JMRI's roster. Operations keeps its own list of locomotives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RosterEntry {
    /// The name JMRI lists this locomotive under. Every entry has a different
    /// name.
    pub id: String,
    /// The name of this locomotive's file in the `roster` folder.
    pub file_name: String,
    /// The road name, such as `ATSF`.
    pub road_name: String,
    /// The road number, such as `2650`.
    pub road_number: String,
    /// Who made the model.
    pub maker: String,
    /// The model, such as `GP7`.
    pub model: String,
    /// Who owns the model.
    pub owner: String,
    /// The comment typed in JMRI, with `\n` for each line break.
    pub comment: String,
    /// The decoder's family in JMRI's decoder library.
    pub decoder_family: String,
    /// The decoder's model in JMRI's decoder library.
    pub decoder_model: String,
}

/// Reads the contents of `roster.xml` and returns the entries in the order they
/// appear there. Any text that is missing from an entry comes back as an empty
/// string.
///
/// # Errors
///
/// Returns an error if the contents are not UTF-8, are not well-formed XML,
/// have a root element other than `roster-config`, or have no `roster` element.
pub fn read_roster(contents: &[u8]) -> Result<Vec<RosterEntry>, RecordFileError> {
    let document = ROSTER_FILE.parse(contents)?;
    let roster = ROSTER_FILE.find_list(&document)?;
    Ok(children(roster, "locomotive").map(entry).collect())
}

fn entry(locomotive: Node<'_, '_>) -> RosterEntry {
    let decoder = children(locomotive, "decoder").next();
    let decoder_text = |attribute| {
        decoder
            .map(|decoder| text_or_empty(decoder, attribute))
            .unwrap_or_default()
    };

    RosterEntry {
        id: text_or_empty(locomotive, "id"),
        file_name: text_or_empty(locomotive, "fileName"),
        road_name: text_or_empty(locomotive, "roadName"),
        road_number: text_or_empty(locomotive, "roadNumber"),
        maker: text_or_empty(locomotive, "mfg"),
        model: text_or_empty(locomotive, "model"),
        owner: text_or_empty(locomotive, "owner"),
        comment: text_or_empty(locomotive, "comment").replace(LINE_BREAK, "\n"),
        decoder_family: decoder_text("family"),
        decoder_model: decoder_text("model"),
    }
}
