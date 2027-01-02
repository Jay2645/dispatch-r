//! Describes why a car cannot be saved.

use dispatchrr_core::{FluentArgs, MessageError, PermanentId};
use dispatchrr_equipment::{ChangeProblem, InventoryItem};
use dispatchrr_web_shell::form::Problem;
use dispatchrr_web_shell::words::{message, message_with};

use crate::car_draft::{IDS, field_showing};
use crate::item_text::name;

/// Asks a person to save again. The server may have saved the car, but its
/// answer never came. If the car is saved already, the second save changes
/// nothing.
pub(crate) fn no_answer() -> Problem {
    problem(None, message("inventory-no-answer"))
}

/// Describes the server's reason.
pub(crate) fn describe(refused: &ChangeProblem, items: &[InventoryItem]) -> Vec<Problem> {
    let (field, text) = match refused {
        ChangeProblem::RefusedValues { fields } => {
            return fields.iter().map(|field| refused_value(field)).collect();
        }
        ChangeProblem::RoadNumberInUse { item } => (
            Some(IDS.number),
            item_name(*item, items)
                .and_then(|item| message_with("inventory-number-in-use", &args("item", &item))),
        ),
        ChangeProblem::ReadsAsLabelCode => (None, message("inventory-reads-as-label")),
        ChangeProblem::IdInUse => (None, message("inventory-already-added")),
        // The form cannot send a label code or a change to an older car.
        ChangeProblem::BadLabelCode { .. }
        | ChangeProblem::BadValues { .. }
        | ChangeProblem::CodeInUse { .. }
        | ChangeProblem::Conflict { .. }
        | ChangeProblem::LabelCodesNotUsed
        | ChangeProblem::NoSuchItem
        | ChangeProblem::NotACar => (None, message("inventory-bad-request")),
    };

    vec![problem(field, text)]
}

fn refused_value(value_name: &str) -> Problem {
    let field = field_showing(value_name);

    let text = match field {
        Some(id) if id == IDS.number => message("inventory-number-refused"),
        Some(id) if id == IDS.weight => message("inventory-weight-refused"),
        Some(_) => message("inventory-text-refused"),
        None => message("inventory-bad-request"),
    };

    problem(field, text)
}

// The page can have an older list without the other item.
fn item_name(id: PermanentId, items: &[InventoryItem]) -> Result<String, MessageError> {
    let item = items.iter().find(|item| item.id == Some(id));
    let name = item.map(name).filter(|name| !name.is_empty());
    name.map_or_else(|| message("inventory-another-item"), Ok)
}

fn args(name: &'static str, value: &str) -> FluentArgs<'static> {
    let mut args = FluentArgs::new();
    args.set(name, value.to_owned());
    args
}

// If a text is missing, the person sees the reason in its place.
pub(crate) fn problem(field: Option<&'static str>, text: Result<String, MessageError>) -> Problem {
    Problem {
        field,
        text: text.unwrap_or_else(|error| error.to_string()),
    }
}
