//! Reads the table of models, real cars, and types of cars that is part of
//! Dispatch-R. Each row names the page that the length comes from.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

use dispatchrr_equipment::{CarFacts, Couplers, Describes, ModelMatch, ModelToLookUp, SourcePage};
use railroad_names::is_same_railroad;
use serde::Deserialize;

const BUILT_IN: &str = include_str!("../data/lengths.toml");

// The home program adds the couplers of a car itself. In a layout kept in feet,
// it adds 2 feet at each end.
const COUPLERS: f64 = 4.0;

// A row outside these limits has a mistake in it, such as inches in place of
// feet.
const SHORTEST: f64 = 10.0;
const LONGEST: f64 = 500.0;

/// Holds the table of car lengths that is part of Dispatch-R.
#[derive(Debug)]
pub struct OwnTable {
    rows: Vec<Row>,
}

/// The table has a mistake in it.
#[derive(Debug)]
pub enum TableError {
    /// The text is not a table of lengths.
    Unreadable(toml::de::Error),
    /// A row has a value that cannot be right.
    BadRow {
        /// The type of car in the row.
        car: String,
        /// Explains the mistake.
        mistake: &'static str,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    #[serde(default)]
    length: Vec<Row>,
}

#[derive(Debug, Deserialize)]
struct Row {
    #[serde(flatten)]
    facts: CarFacts,
    road: Option<String>,
    first_number: Option<u32>,
    last_number: Option<u32>,
    feet: f64,
    couplers: Couplers,
    source: String,
    url: String,
    // The program does not use the next three values. They help a person who
    // corrects the table.
    #[serde(rename = "read_on")]
    _read_on: String,
    #[serde(rename = "checked")]
    _checked: bool,
    #[serde(rename = "note")]
    _note: String,
    // Serde cannot refuse unknown fields in a struct with a flattened field.
    #[serde(flatten)]
    unknown: BTreeMap<String, toml::Value>,
}

impl OwnTable {
    /// Reads the table that is part of this program.
    ///
    /// # Errors
    ///
    /// If the table has a mistake in it, the error names the mistake.
    pub fn built_in() -> Result<Self, TableError> {
        Self::read(BUILT_IN)
    }

    /// Reads a table in the format of `data/lengths.toml`.
    ///
    /// # Errors
    ///
    /// If the table has a mistake in it, the error names the mistake.
    pub fn read(text: &str) -> Result<Self, TableError> {
        let table: Table = toml::from_str(text).map_err(TableError::Unreadable)?;

        for row in &table.length {
            if let Some(mistake) = row.mistake() {
                let car = row.facts.car_type.clone();
                return Err(TableError::BadRow { car, mistake });
            }
        }

        Ok(Self { rows: table.length })
    }

    /// Returns the rows with the same road name and road number, from short to
    /// long. If no row fits the model, the list is empty. Many models fit no
    /// row, because the table has only a few of the cars that exist.
    pub fn find(&self, model: &ModelToLookUp) -> Vec<ModelMatch> {
        let rows = self.rows.iter().filter(|row| row.has_same_number(model));
        let mut matches: Vec<_> = rows.map(Row::to_match).collect();
        matches.sort_by_key(|found| found.body_feet);
        matches
    }
}

impl Row {
    fn to_match(&self) -> ModelMatch {
        ModelMatch {
            facts: self.facts.clone(),
            road_name: self.road.clone(),
            road_numbers: self.numbers(),
            body_feet: self.body_feet(),
            page: SourcePage {
                name: self.source.clone(),
                address: self.url.clone(),
                couplers: self.couplers,
            },
        }
    }

    fn mistake(&self) -> Option<&'static str> {
        if !self.unknown.is_empty() {
            return Some("a field has an unknown name");
        }

        // The form for a car shows the address as a link. A link that starts
        // with `javascript:` could run a program in the browser.
        if !self.url.starts_with("https://") {
            return Some("the address does not start with https://");
        }

        if self.source.trim().is_empty() {
            return Some("the source has no name");
        }

        if !(SHORTEST..=LONGEST).contains(&self.feet) {
            return Some("the length cannot be right");
        }

        let is_model = self.facts.describes == Describes::Model;

        if is_model && (self.facts.maker.is_none() || self.facts.scale.is_none()) {
            return Some("a model needs a maker and a scale");
        }

        let has_numbers = self.first_number.is_some() || self.last_number.is_some();

        if has_numbers && (self.road.is_none() || self.numbers().is_none()) {
            return Some("a range needs a road, a first number, and a last number");
        }

        if self.facts.describes == Describes::RealCar && self.numbers().is_none() {
            return Some("a real car needs a range of numbers");
        }

        None
    }

    fn numbers(&self) -> Option<(u32, u32)> {
        let (first, last) = (self.first_number?, self.last_number?);
        (first <= last).then_some((first, last))
    }

    fn has_same_number(&self, model: &ModelToLookUp) -> bool {
        let (Some(road), Some((first, last))) = (&self.road, self.numbers()) else {
            return false;
        };

        digits(&model.road_number).is_some_and(|number| (first..=last).contains(&number))
            && is_same_road(road, &model.road_name)
    }

    // Returns the length without the couplers in whole feet. The length is
    // rounded up, because a train that is longer than its recorded length may
    // not fit on its track. If the source does not mention the couplers, they
    // are not taken off.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "`mistake` refuses a length that is not between 10 and 500"
    )]
    fn body_feet(&self) -> u32 {
        let couplers = match self.couplers {
            Couplers::Included => COUPLERS,
            Couplers::NotIncluded | Couplers::NotStated => 0.0,
        };

        (self.feet - couplers).ceil() as u32
    }
}

// A person can type `atsf`. The list of railroads has only `ATSF`.
fn is_same_road(row_road: &str, typed: &str) -> bool {
    let typed = typed.trim();
    row_road.eq_ignore_ascii_case(typed)
        || is_same_railroad(row_road, typed)
        || is_same_railroad(row_road, &typed.to_uppercase())
}

// Dispatch-R adds a hyphen and a number to the second car with the same road
// number, as in `3150-2`. The real car had the road number `3150`.
fn digits(road_number: &str) -> Option<u32> {
    let number = road_number.split('-').next().unwrap_or_default();
    number.trim().parse().ok()
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(error) => write!(f, "cannot read the table of car lengths: {error}"),
            Self::BadRow { car, mistake } => {
                write!(
                    f,
                    "a row for \"{car}\" in the table of car lengths: {mistake}"
                )
            }
        }
    }
}

impl Error for TableError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Unreadable(error) => Some(error),
            Self::BadRow { .. } => None,
        }
    }
}
