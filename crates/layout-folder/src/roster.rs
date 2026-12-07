//! The roster, read from the index `roster.xml`. Only the locomotives the index lists are
//! entries; the per-locomotive files are named, not opened.

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

use crate::document::{Document, ElementId};
use crate::error::Error;
use crate::problem::{Problem, Problems};
use crate::stock::{IdClash, keep_first};
use crate::values;

/// The root element of the roster index.
const ROSTER_ROOT: &str = "roster-config";
const GROUP_PREFIX: &str = "RosterGroup:";
const DURATION_KEY: &str = "OperatingDuration";

/// The DCC address a roster entry says its decoder has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RosterAddress {
    /// The number.
    pub number: u32,
    /// Whether it is a long address. It is none exactly when the file does not say: for the
    /// protocol `dcc`, which does not settle it, and for an address that only the index's
    /// `dccAddress` gives. Otherwise it is some: `dcc_short` and `dcc_long` say, and
    /// `dcclocoaddress` says long for `longaddress="yes"` and short for any other value or none.
    pub is_long: Option<bool>,
}

/// A named function of a locomotive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionLabel {
    /// The function's number.
    pub number: u32,
    /// Whether it latches.
    pub lockable: bool,
    /// What it is called.
    pub text: String,
}

/// A locomotive the roster index lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RosterEntry {
    /// The element in the index.
    pub element: ElementId,
    /// The roster name, unique in the roster.
    pub id: String,
    /// The name of its own file.
    pub file_name: Option<String>,
    /// Where its own file is, in the roster's files folder.
    pub file_path: Option<PathBuf>,
    /// The reporting mark; often empty.
    pub road_name: Option<String>,
    /// The number; often empty.
    pub road_number: Option<String>,
    /// The DCC address.
    pub dcc_address: Option<RosterAddress>,
    /// The decoder's model, from JMRI's decoder library.
    pub decoder_model: Option<String>,
    /// The decoder's family.
    pub decoder_family: Option<String>,
    /// The model of locomotive.
    pub model: Option<String>,
    /// Who made it.
    pub maker: Option<String>,
    /// Who owns it.
    pub owner: Option<String>,
    /// The free-text comment.
    pub comment: Option<String>,
    /// The named functions.
    pub function_labels: Vec<FunctionLabel>,
    /// The roster groups it belongs to.
    pub groups: Vec<String>,
    /// Seconds the locomotive has been run.
    pub running_time: Option<u64>,
}

/// The locomotives of the roster index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Roster {
    /// The entries, in file order. An entry with no id, and the second of two entries with the
    /// same id, are not among them; a second entry is not read, so its problems are not listed.
    pub entries: Vec<RosterEntry>,
    /// The entries left out because an earlier one has the same id. The first is kept.
    pub clashes: Vec<IdClash>,
    /// The values that could not be read, each in an entry that is still listed, and the
    /// entries left out for having no id.
    pub problems: Vec<Problem>,
}

impl Roster {
    /// Reads a `roster.xml` document. `files_dir` is the folder of the per-locomotive files.
    ///
    /// # Errors
    /// Returns an error if the document is not a roster index. A value that is not what its
    /// attribute should hold, and a file name that leaves the roster's files folder, are
    /// listed in `problems` and the entry is read without them.
    pub fn from_document(doc: &Document, files_dir: &Path) -> Result<Self, Error> {
        let root = values::expect_root(doc, ROSTER_ROOT)?;
        let roster = values::required_child(doc, root, "roster")?;
        let mut problems = Problems::default();
        let mut entries: Vec<RosterEntry> = Vec::new();
        let mut places: HashMap<String, ElementId> = HashMap::new();
        let mut clashes = Vec::new();
        for element in doc.children_named(roster, "locomotive") {
            let id = match values::required(doc, element, "id") {
                Ok(id) => id,
                Err(error) => {
                    problems.report(element, error);
                    continue;
                }
            };
            if let Some(kept) = keep_first(&mut places, &id, element) {
                clashes.push(IdClash {
                    id,
                    kept,
                    dropped: element,
                });
                continue;
            }
            entries.push(read_entry(doc, element, id, files_dir, &mut problems));
        }
        Ok(Self {
            entries,
            clashes,
            problems: problems.into_vec(),
        })
    }
}

fn read_entry(
    doc: &Document,
    element: ElementId,
    id: String,
    files_dir: &Path,
    problems: &mut Problems,
) -> RosterEntry {
    let file_name = problems.keep(element, values::text(doc, element, "fileName"));
    let file_path = file_name.as_deref().and_then(|name| {
        let path = file_in(doc, element, files_dir, name);
        path.map_err(|error| problems.report(element, error)).ok()
    });
    let decoder = doc.child_named(element, "decoder");
    let pairs = read_pairs(doc, element, problems);
    let mut text = |name: &str| problems.keep(element, values::text(doc, element, name));
    let road_name = text("roadName");
    let road_number = text("roadNumber");
    let model = text("model");
    let maker = text("mfg");
    let owner = text("owner");
    let comment = text("comment");
    let mut decoder_text = |name: &str| {
        let decoder = decoder?;
        problems.keep(decoder, values::text(doc, decoder, name))
    };
    let decoder_model = decoder_text("model");
    let decoder_family = decoder_text("family");
    RosterEntry {
        element,
        id,
        file_name,
        file_path,
        road_name,
        road_number,
        dcc_address: read_address(doc, element, problems),
        decoder_model,
        decoder_family,
        model,
        maker,
        owner,
        comment,
        function_labels: read_labels(doc, element, problems),
        groups: groups(&pairs),
        running_time: running_time(doc, &pairs, problems),
    }
}

/// The file called `name` in `files_dir`, refusing a name that leaves it.
fn file_in(
    doc: &Document,
    element: ElementId,
    files_dir: &Path,
    name: &str,
) -> Result<PathBuf, Error> {
    let stays_inside = Path::new(name)
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    if !stays_inside {
        return Err(values::bad_value(doc, element, "fileName", name));
    }
    Ok(files_dir.join(name))
}

/// What a `protocol` says about an address.
enum Protocol {
    /// One of the three `dcc` forms, and whether it says long or short.
    Dcc(Option<bool>),
    /// A protocol JMRI knows that is not DCC: a valid entry with no DCC address.
    NotDcc,
    /// Not a protocol JMRI knows, an empty one included: no usable address and a problem.
    Unknown,
}

/// The protocols JMRI knows that are not DCC.
const NOT_DCC: [&str; 8] = [
    "selectrix",
    "motorola",
    "mfx",
    "m4",
    "openlcb",
    "tmcc1",
    "tmcc2",
    "lgb",
];

/// Takes a protocol exactly as written: no space is trimmed and the case is not changed.
fn classify(protocol: &str) -> Protocol {
    match protocol {
        "dcc_short" => Protocol::Dcc(Some(false)),
        "dcc_long" => Protocol::Dcc(Some(true)),
        // Plain `dcc` does not settle it.
        "dcc" => Protocol::Dcc(None),
        other if NOT_DCC.contains(&other) => Protocol::NotDcc,
        _ => Protocol::Unknown,
    }
}

/// The protocol makes the address no DCC address.
struct NoDccAddress;

/// What the `protocol` child of `locoaddress` makes of an address that has been read: the
/// long or short it says, or none when it is no DCC address. A protocol that is not a known
/// one is listed as a problem.
fn dcc_protocol(
    doc: &Document,
    protocol_child: ElementId,
    problems: &mut Problems,
) -> Result<Option<bool>, NoDccAddress> {
    let written = problems.keep(protocol_child, doc.text(protocol_child));
    let written = written.as_deref().unwrap_or_default();
    match classify(written) {
        Protocol::Dcc(is_long) => Ok(is_long),
        Protocol::NotDcc => Err(NoDccAddress),
        Protocol::Unknown => {
            let error = values::bad_value(doc, protocol_child, "protocol", written);
            problems.report(protocol_child, error);
            Err(NoDccAddress)
        }
    }
}

/// The address of an entry, in the order the reference gives: the `number` and `protocol`
/// children of `locoaddress`; when `locoaddress` has no `number` child, its `dcclocoaddress`
/// child; and the index's `dccAddress` attribute only when there is no `locoaddress`.
fn read_address(
    doc: &Document,
    element: ElementId,
    problems: &mut Problems,
) -> Option<RosterAddress> {
    let Some(address) = doc.child_named(element, "locoaddress") else {
        let number = problems.keep(element, values::number(doc, element, "dccAddress"));
        return number.map(|number| RosterAddress {
            number,
            is_long: None,
        });
    };
    if let Some(number_child) = doc.child_named(address, "number") {
        return read_numbered_address(doc, address, number_child, problems);
    }
    // With no `number` child the protocol is not required, but a protocol that is there has
    // to be one of the DCC forms for the address to be a DCC address.
    if let Some(protocol_child) = doc.child_named(address, "protocol") {
        dcc_protocol(doc, protocol_child, problems).ok()?;
    }
    let child = doc.child_named(address, "dcclocoaddress")?;
    let number = problems.keep(child, values::number(doc, child, "number"))?;
    // A `longaddress` that cannot be read gives no address: long 3 and short 3 are different
    // locomotives.
    let long = values::text(doc, child, "longaddress")
        .map_err(|error| problems.report(child, error))
        .ok()?;
    Some(RosterAddress {
        number,
        is_long: Some(long.as_deref() == Some("yes")),
    })
}

/// The address of the `number` and `protocol` children of `locoaddress`. A number that is not
/// whole, with no space trimmed, gives no address (an empty one is how JMRI clears an
/// address, and is not a problem). A whole number needs a protocol that is one of the three
/// DCC forms: another protocol JMRI knows gives no address, and a missing, empty or unknown
/// one gives no address and a problem.
fn read_numbered_address(
    doc: &Document,
    address: ElementId,
    number_child: ElementId,
    problems: &mut Problems,
) -> Option<RosterAddress> {
    let written = problems.keep(number_child, doc.text(number_child))?;
    let parsed = written.parse::<u32>();
    let number = parsed.map_err(|_| values::bad_value(doc, number_child, "number", &written));
    let number = problems.keep(number_child, number.map(Some))?;
    let Some(protocol_child) = doc.child_named(address, "protocol") else {
        problems.report(
            address,
            Error::MissingElement {
                file: doc.name().to_string(),
                name: "protocol",
            },
        );
        return None;
    };
    let is_long = dcc_protocol(doc, protocol_child, problems).ok()?;
    Some(RosterAddress { number, is_long })
}

/// The function labels; one with no number is left out and listed.
fn read_labels(doc: &Document, element: ElementId, problems: &mut Problems) -> Vec<FunctionLabel> {
    let Some(labels) = doc.child_named(element, "functionlabels") else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for label in doc.children_named(labels, "functionlabel") {
        // A number that is not a number is listed by `number`; a missing one is listed here.
        let number = match values::number(doc, label, "num") {
            Ok(Some(number)) => number,
            Ok(None) => {
                problems.report(label, missing_number(doc, label));
                continue;
            }
            Err(error) => {
                problems.report(label, error);
                continue;
            }
        };
        found.push(FunctionLabel {
            number,
            lockable: problems.keep(label, values::flag(doc, label, "lockable")),
            text: problems
                .keep(label, doc.text(label))
                .map(String::from)
                .unwrap_or_default(),
        });
    }
    found
}

fn missing_number(doc: &Document, label: ElementId) -> Error {
    Error::MissingAttribute {
        file: doc.name().to_string(),
        element: doc.element_name(label).unwrap_or_default().to_string(),
        attribute: "num",
    }
}

/// One `keyvaluepair` of the locomotive's own attributes.
struct Pair {
    element: ElementId,
    key: String,
    value: String,
}

fn read_pairs(doc: &Document, element: ElementId, problems: &mut Problems) -> Vec<Pair> {
    let Some(pairs) = doc.child_named(element, "attributepairs") else {
        return Vec::new();
    };
    let mut child_text = |pair: ElementId, name: &str| {
        let text = doc.child_named(pair, name).map(|child| doc.text(child));
        let found = problems.keep(pair, text.unwrap_or(Ok(None)));
        found.map(String::from).unwrap_or_default()
    };
    doc.children_named(pairs, "keyvaluepair")
        .map(|pair| Pair {
            element: pair,
            key: child_text(pair, "key"),
            value: child_text(pair, "value"),
        })
        .collect()
}

/// The groups a locomotive belongs to: each key `RosterGroup:<name>` with the value `yes`.
fn groups(pairs: &[Pair]) -> Vec<String> {
    let member = |pair: &&Pair| pair.value == "yes";
    let named = pairs
        .iter()
        .filter(member)
        .filter_map(|pair| pair.key.strip_prefix(GROUP_PREFIX));
    named.map(str::to_string).collect()
}

fn running_time(doc: &Document, pairs: &[Pair], problems: &mut Problems) -> Option<u64> {
    let found = pairs.iter().find(|pair| pair.key == DURATION_KEY);
    let pair = found.filter(|pair| !pair.value.is_empty())?;
    let parsed = pair.value.parse();
    let seconds =
        parsed.map_err(|_| values::bad_value(doc, pair.element, DURATION_KEY, &pair.value));
    problems.keep(pair.element, seconds.map(Some))
}
