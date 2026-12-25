//! Reads the locomotives from [JMRI](https://www.jmri.org/)'s
//! `operations/OperationsEngineRoster.xml`.
//!
//! In JMRI, all locomotives of the same model share one type, length,
//! horsepower, weight, and B-unit setting. When two locomotives of the same
//! model disagree in the file, JMRI goes by the later one. If a locomotive has
//! no model, JMRI reads its type and length but ignores its horsepower, weight,
//! and B-unit setting.
//!
//! If a value is missing, we leave it empty. JMRI has its own values for some
//! models and adds them the next time it saves the file.

use std::collections::HashMap;

use roxmltree::Node;

use crate::record_file::{
    OPERATIONS_ROOT, RecordFile, RecordFileError, children, is_true, text_or_empty, whole_number,
};
use crate::rolling_stock::{RollingStock, RollingStockList, TrainStatus};

pub(crate) const LOCOMOTIVE_FILE: RecordFile = RecordFile {
    name: "OperationsEngineRoster.xml",
    root: OPERATIONS_ROOT,
    list: "engines",
};

/// A locomotive in JMRI's Operations, which is separate from JMRI's roster.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locomotive {
    /// The values that both cars and locomotives have, such as the road number.
    /// If the locomotive has a model, the type and length come from the model.
    pub common: RollingStock,
    /// The train and destination that JMRI has for this locomotive.
    pub train: TrainStatus,
    /// The model name, such as `GP7`, or empty if there is none.
    pub model: String,
    /// The horsepower of the model, or `None` if the file does not give one.
    pub horsepower: Option<String>,
    /// How many tons a real locomotive of this model weighs, or `None` if the
    /// file does not give a weight.
    pub weight_tons: Option<String>,
    /// Whether the model is a B unit, which has no cab.
    pub b_unit: bool,
    /// The name of the consist the locomotive belongs to, or empty if there is
    /// none. A consist is a group of locomotives that run together.
    pub consist: String,
    /// Whether the locomotive leads its consist.
    pub leads_consist: bool,
}

/// Reads the locomotives from the contents of
/// `operations/OperationsEngineRoster.xml`. If the file leaves out a text
/// value, that value is empty text.
///
/// # Errors
///
/// Returns an error if the contents are not UTF-8, are not well-formed XML,
/// have a root element other than `operations-config`, or have no `engines`
/// element.
pub fn read_locomotives(contents: &[u8]) -> Result<RollingStockList<Locomotive>, RecordFileError> {
    let document = LOCOMOTIVE_FILE.parse(contents)?;
    let engines = LOCOMOTIVE_FILE.find_list(&document)?;
    let models = read_models(engines);
    Ok(RollingStockList::read(
        engines,
        "engine",
        |engine, current| locomotive(engine, current, &models),
    ))
}

#[derive(Default)]
struct Model {
    type_name: String,
    length: Option<u32>,
    horsepower: Option<String>,
    weight_tons: Option<String>,
    b_unit: bool,
}

impl Model {
    // A later locomotive of the model replaces the model's values, even with an
    // empty value. If the locomotive leaves a value out, the model keeps the
    // value it has.
    fn update(&mut self, engine: Node<'_, '_>) {
        if engine.has_attribute("type") {
            self.type_name = text_or_empty(engine, "type");
        }

        if engine.has_attribute("length") {
            self.length = whole_number(engine, "length");
        }

        if let Some(horsepower) = engine.attribute("hp") {
            self.horsepower = Some(horsepower.to_owned());
        }

        if let Some(weight_tons) = engine.attribute("weightTons") {
            self.weight_tons = Some(weight_tons.to_owned());
        }

        if engine.has_attribute("bUnit") {
            self.b_unit = is_true(engine, "bUnit");
        }
    }
}

fn read_models(engines: Node<'_, '_>) -> HashMap<String, Model> {
    let mut models: HashMap<String, Model> = HashMap::new();

    for engine in children(engines, "engine") {
        let name = text_or_empty(engine, "model");

        if name.is_empty() {
            continue;
        }

        models.entry(name).or_default().update(engine);
    }

    models
}

fn locomotive(
    engine: Node<'_, '_>,
    current: Node<'_, '_>,
    models: &HashMap<String, Model>,
) -> Locomotive {
    let mut locomotive = Locomotive {
        common: RollingStock::from_elements(engine, current),
        train: TrainStatus::from_element(current),
        model: text_or_empty(engine, "model"),
        horsepower: None,
        weight_tons: None,
        b_unit: false,
        consist: text_or_empty(engine, "consist"),
        leads_consist: is_true(engine, "leadConsist"),
    };

    let Some(model) = models.get(&locomotive.model) else {
        return locomotive;
    };

    locomotive.common.type_name.clone_from(&model.type_name);
    locomotive.common.length = model.length;
    locomotive.horsepower.clone_from(&model.horsepower);
    locomotive.weight_tons.clone_from(&model.weight_tons);
    locomotive.b_unit = model.b_unit;
    locomotive
}
