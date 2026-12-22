//! The locomotives in JMRI's `operations/OperationsEngineRoster.xml`.
//!
//! JMRI stores the type, length, horsepower, weight, and B-unit setting by
//! model. When two locomotives of a model disagree, JMRI uses the later one in
//! the file. A locomotive with no model keeps its own type and length, and JMRI
//! ignores the other three.
//!
//! Not done yet: when the file leaves a value out, JMRI fills it in for some
//! models, and this reader does not. This reader should also leave out clones,
//! the stand-ins JMRI adds for a train that uses a quick-service track.

use std::collections::HashMap;

use roxmltree::Node;

use crate::operations_file::{
    OperationsFileError, attribute_or_empty, children, length, read_list,
};
use crate::rolling_stock::{RollingStock, RollingStockList, rolling_stock};

/// A locomotive in JMRI's Operations, which is separate from JMRI's roster.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locomotive {
    /// The values that cars have too, such as the road number. The type and
    /// length come from the model, if there is one.
    pub common: RollingStock,
    /// The model name, such as `GP7`, or empty if there is none.
    pub model: String,
    /// The model's horsepower, or `None` if the file has none for the model.
    pub horsepower: Option<String>,
    /// The weight in tons of a real locomotive of this model, or `None` if the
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
/// `operations/OperationsEngineRoster.xml`. A missing text value is read as
/// empty text.
///
/// # Errors
///
/// Returns an error if the contents are not UTF-8, are not well-formed XML,
/// have a root element other than `operations-config`, or have no `engines`
/// element.
pub fn read_locomotives(
    contents: &[u8],
) -> Result<RollingStockList<Locomotive>, OperationsFileError> {
    read_list(
        contents,
        "OperationsEngineRoster.xml",
        "engines",
        |engines| {
            let nodes: Vec<Node<'_, '_>> = children(engines, "engine").collect();
            let models = model_values(&nodes);
            let all = nodes.into_iter().map(|node| locomotive(node, &models));
            RollingStockList::new(all, |locomotive| &locomotive.common)
        },
    )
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
