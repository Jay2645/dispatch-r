//! Draws the form for a new car.

use dioxus::prelude::*;
use dispatchrr_core::PermanentId;
use dispatchrr_equipment::{CarChange, CarValues, ChangeProblem, InventoryItem};
use dispatchrr_web_shell::browser::BrowserTask;
use dispatchrr_web_shell::form::{Form, SaveTask, TextField, TextKind};
use dispatchrr_web_shell::words::message;

use crate::car_draft::{CarDraft, IDS};
use crate::car_problems::{describe, no_answer};

/// Sends one change to the server. The error is the server's refusal, or `None`
/// if no answer came. It cannot hold the other answers in section 3 of record
/// 0012, such as `not_saved`.
pub type ChangeTask = BrowserTask<Result<(), Option<ChangeProblem>>>;

/// Draws the form for a new car.
// TODO: Let a person enter the length, the label, the place, and the value of
// the car, and mark it as out of service. Offer the types, roads, and colors of
// the layout. Without that, "Coal Hopper" becomes a new type beside `HopCoal`.
// Let a car have no road or number.
#[component]
pub fn CarForm(
    /// A new permanent ID for the car.
    record: PermanentId,
    /// Every car and locomotive of the layout.
    items: ReadSignal<Vec<InventoryItem>>,
    save: Callback<CarChange, ChangeTask>,
    /// After a save, the form calls this function with the values that it sent.
    /// The server can add a copy number to the road number.
    // TODO: Pass on the values from the server's answer.
    on_saved: EventHandler<CarValues>,
    on_cancel: EventHandler<()>,
) -> Element {
    let texts = use_hook(|| CarDraft::default().map(Signal::<String>::new));

    let save = move |()| -> SaveTask {
        Box::pin(async move {
            let values = texts.map(|text| text.peek().clone()).values()?;
            let now = Box::new(values.clone());

            match save.call(CarChange::Add { record, now }).await {
                Ok(()) => {
                    on_saved.call(values);
                    Ok(())
                }
                Err(Some(refused)) => Err(describe(&refused, &items.peek())),
                Err(None) => Err(vec![no_answer()]),
            }
        })
    };

    rsx! {
        Form { save, on_cancel,
            TextField {
                name: IDS.road,
                label: message("inventory-road")?,
                example: message("inventory-road-example")?,
                text: texts.road,
            }
            // Some road numbers have a letter, such as 10B. The number keyboard
            // of a phone has no letters.
            TextField {
                name: IDS.number,
                label: message("inventory-number")?,
                example: message("inventory-number-example")?,
                text: texts.number,
            }
            TextField {
                name: IDS.name,
                label: message("inventory-name")?,
                example: message("inventory-name-example")?,
                text: texts.name,
            }
            TextField {
                name: IDS.description,
                label: message("inventory-description")?,
                example: message("inventory-description-example")?,
                kind: TextKind::Lines,
                text: texts.description,
            }
            TextField {
                name: IDS.car_type,
                label: message("inventory-type")?,
                example: message("inventory-type-example")?,
                text: texts.car_type,
            }
            TextField {
                name: IDS.color,
                label: message("inventory-paint")?,
                example: message("inventory-paint-example")?,
                text: texts.color,
            }
            TextField {
                name: IDS.weight,
                label: message("inventory-weight")?,
                example: message("inventory-weight-example")?,
                kind: TextKind::Number,
                text: texts.weight,
            }
            TextField {
                name: IDS.built,
                label: message("inventory-built")?,
                example: message("inventory-built-example")?,
                text: texts.built,
            }
            TextField {
                name: IDS.owner,
                label: message("inventory-owner")?,
                example: message("inventory-owner-example")?,
                text: texts.owner,
            }
        }
    }
}
