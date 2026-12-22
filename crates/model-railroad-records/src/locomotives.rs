//! The locomotives in JMRI's `operations/OperationsEngineRoster.xml`.
//!
//! In JMRI, all locomotives of the same model share one type, length,
//! horsepower, weight, and B-unit setting. If the file gives different values,
//! JMRI uses the last value. If a locomotive has no model, JMRI reads only its
//! type and length.
//!
//! Not done yet: JMRI has built-in values for some models and uses them when
//! the file gives none. This crate leaves those values empty.

use std::collections::HashMap;

use roxmltree::Node;

use crate::record_file::{
    RecordFile, RecordFileError, attribute_or_empty, children, length, read_list,
};
use crate::rolling_stock::{RollingStock, RollingStockList, rolling_stock};

/// A locomotive in JMRI's Operations, which is separate from JMRI's roster.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locomotive {
    /// The values that both cars and locomotives have, such as the road number.
    /// The type and length come from the model, if there is one.
    pub common: RollingStock,
    /// The model name, such as `GP7`, or empty if there is none.
    pub model: String,
    /// The horsepower of the model, or `None` if the file does not give one.
    pub horsepower: Option<String>,
    /// How many tons a real locomotive of this model weighs, or `None` if the
    /// file has none for the model.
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
    let file = RecordFile::operations("OperationsEngineRoster.xml", "engines");
    read_list(contents, file, |engines| {
        let nodes: Vec<Node<'_, '_>> = children(engines, "engine").collect();
        let models = model_values(&nodes);
        let all = nodes.into_iter().map(|node| locomotive(node, &models));
        RollingStockList::new(all, |locomotive| &locomotive.common)
    })
}

const MODEL_ATTRIBUTES: [&str; 5] = ["type", "length", "hp", "weightTons", "bUnit"];

/// Finds which locomotive gives a model each of its values. When several
/// locomotives of the model have a value, the one listed last wins, even if its
/// value is empty.
fn model_values<'a, 'input>(
    nodes: &[Node<'a, 'input>],
) -> HashMap<(&'a str, &'static str), Node<'a, 'input>> {
    let mut models = HashMap::new();

    for node in nodes {
        let Some(model) = node.attribute("model").filter(|model| !model.is_empty()) else {
            continue;
        };

        for name in MODEL_ATTRIBUTES {
            if node.has_attribute(name) {
                models.insert((model, name), *node);
            }
        }
    }

    models
}

fn locomotive(
    node: Node<'_, '_>,
    models: &HashMap<(&str, &'static str), Node<'_, '_>>,
) -> Locomotive {
    let model = attribute_or_empty(node, "model");
    let source = |name| models.get(&(model.as_str(), name)).copied();
    let model_value = |name| source(name).map(|source| attribute_or_empty(source, name));
    let mut common = rolling_stock(node);

    if !model.is_empty() {
        common.type_name = model_value("type").unwrap_or_default();
        common.length = source("length").and_then(length);
    }

    Locomotive {
        common,
        horsepower: model_value("hp"),
        weight_tons: model_value("weightTons"),
        b_unit: model_value("bUnit").is_some_and(|b_unit| b_unit == "true"),
        consist: attribute_or_empty(node, "consist"),
        leads_consist: node.attribute("leadConsist") == Some("true"),
        model,
    }
}
