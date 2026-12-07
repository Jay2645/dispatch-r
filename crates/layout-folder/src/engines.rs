//! Locomotives in Operations, read from `operations/OperationsEngineRoster.xml`.

use std::collections::HashMap;

use crate::document::{Document, ElementId};
use crate::error::Error;
use crate::problem::Problems;
use crate::stock::{Stock, StockList};
use crate::values::{self, OPERATIONS_ROOT};

/// An Operations locomotive. The type, length, horsepower, weight and cab-less flag are the
/// model's: every engine of a model has the values of the last one of that model in the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Engine {
    /// What cars and locomotives have in common.
    pub stock: Stock,
    /// The model name; none when it has no model.
    pub model: Option<String>,
    /// The type, such as Diesel or Steam.
    pub engine_type: Option<String>,
    /// The length.
    pub length: Option<String>,
    /// The horsepower; none without a model.
    pub hp: Option<String>,
    /// The weight in tons; none without a model.
    pub weight_tons: Option<String>,
    /// Whether it is a cab-less unit; false without a model.
    pub b_unit: bool,
    /// The consist it is in.
    pub consist: Option<String>,
    /// The lead locomotive of its consist.
    pub lead_consist: Option<String>,
}

impl AsRef<Stock> for Engine {
    fn as_ref(&self) -> &Stock {
        &self.stock
    }
}

impl AsMut<Stock> for Engine {
    fn as_mut(&mut self) -> &mut Stock {
        &mut self.stock
    }
}

/// The Operations locomotives of a layout, with the clones that stand in for some of them.
pub type Engines = StockList<Engine>;

/// The values one model name carries.
#[derive(Debug, Clone)]
struct ModelValues {
    engine_type: Option<String>,
    length: Option<String>,
    hp: Option<String>,
    weight_tons: Option<String>,
    b_unit: bool,
}

impl StockList<Engine> {
    /// Reads the locomotives of an `OperationsEngineRoster.xml` document.
    ///
    /// # Errors
    /// Returns an error if the document is not an engines file. A value that is not what its
    /// attribute should hold is listed in `problems` and the engine is read without it.
    pub fn from_document(doc: &Document) -> Result<Self, Error> {
        let mut problems = Problems::default();
        let models = model_values(doc, &mut problems)?;
        Self::read(
            doc,
            "engines",
            "engine",
            problems,
            |doc, element, stock, problems| read_engine(doc, element, stock, &models, problems),
        )
    }
}

/// The values of each model: those of the last engine of that model in the file. A value of
/// an engine that has a model that cannot be read is listed here, and only here.
fn model_values(
    doc: &Document,
    problems: &mut Problems,
) -> Result<HashMap<String, ModelValues>, Error> {
    let root = values::expect_root(doc, OPERATIONS_ROOT)?;
    let engines = values::required_child(doc, root, "engines")?;
    let mut models = HashMap::new();
    for element in doc.children_named(engines, "engine") {
        if let Some(model) = problems.keep(element, values::text(doc, element, "model")) {
            models.insert(model, read_model_values(doc, element, problems));
        }
    }
    Ok(models)
}

fn read_model_values(doc: &Document, element: ElementId, problems: &mut Problems) -> ModelValues {
    let mut text = |name: &str| problems.keep(element, values::text(doc, element, name));
    let engine_type = text("type");
    let length = text("length");
    let hp = text("hp");
    let weight_tons = text("weightTons");
    ModelValues {
        engine_type,
        length,
        hp,
        weight_tons,
        b_unit: problems.keep(element, values::flag(doc, element, "bUnit")),
    }
}

fn read_engine(
    doc: &Document,
    element: ElementId,
    stock: Stock,
    models: &HashMap<String, ModelValues>,
    problems: &mut Problems,
) -> Engine {
    // The model is read here a second time and its problem, if any, was listed when the
    // models were read; so were the attributes of an engine that has a model.
    let model = values::text(doc, element, "model").ok().flatten();
    let shared = match model.as_ref().and_then(|name| models.get(name)) {
        Some(values) => values.clone(),
        // An engine with no model keeps its own type and length; JMRI drops the rest.
        None => ModelValues {
            engine_type: problems.keep(element, values::text(doc, element, "type")),
            length: problems.keep(element, values::text(doc, element, "length")),
            hp: None,
            weight_tons: None,
            b_unit: false,
        },
    };
    Engine {
        stock,
        model,
        engine_type: shared.engine_type,
        length: shared.length,
        hp: shared.hp,
        weight_tons: shared.weight_tons,
        b_unit: shared.b_unit,
        consist: problems.keep(element, values::text(doc, element, "consist")),
        lead_consist: problems.keep(element, values::text(doc, element, "leadConsist")),
    }
}
