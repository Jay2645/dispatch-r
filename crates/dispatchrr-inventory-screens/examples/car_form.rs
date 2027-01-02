//! This example opens the form for a new car. A made-up server refuses the
//! first save of a car, in a different way for each of these colors:
//!
//! - Orange: another car has the road and number.
//! - Yellow: the server refuses the number, the weight, and the description.
//! - Blue: the connection is broken.
//!
//! ```sh
//! dx serve --web --package dispatchrr-inventory-screens --example car_form
//! ```

use std::time::Duration;

use dioxus::prelude::*;
use dispatchrr_core::{FluentArgs, TextFile};
use dispatchrr_equipment::{
    CarChange, CarValues, ChangeProblem, CommonDetails, InventoryItem, ItemKeys, ModelDetails,
    RecordKeys, RoadNumber,
};
use dispatchrr_inventory_screens::{CarForm, ChangeTask, STYLE_SHEET, TEXT_FILES};
use dispatchrr_web_shell::browser::show_page;
use dispatchrr_web_shell::words::{self, message, message_with};
use futures_timer::Delay;

const EXAMPLE_TEXT_FILES: &[TextFile] = &[
    TextFile {
        language: "en-GB",
        path: "crates/dispatchrr-inventory-screens/i18n/en-GB/example-car-form.ftl",
        text: include_str!("../i18n/en-GB/example-car-form.ftl"),
    },
    TextFile {
        language: "en-US",
        path: "crates/dispatchrr-inventory-screens/i18n/en-US/example-car-form.ftl",
        text: include_str!("../i18n/en-US/example-car-form.ftl"),
    },
];

const SAVE_TIME: Duration = Duration::from_millis(500);

const NEW_ID: &str = "2222222222222";

// Each car has an ID, a road, a number, and a type.
const CARS: [(&str, &str, &str, &str); 2] = [
    ("2222222222223", "ATSF", "12045", "Boxcar"),
    ("2222222222224", "SP", "33501", "Caboose"),
];

fn main() {
    dioxus::launch(page);
}

fn page() -> Element {
    let files = [
        words::TEXT_FILES,
        dispatchrr_equipment::TEXT_FILES,
        dispatchrr_look_friendly::TEXT_FILES,
        TEXT_FILES,
        EXAMPLE_TEXT_FILES,
    ]
    .concat();
    let looks = &[dispatchrr_look_friendly::LOOK];
    show_page(&files, STYLE_SHEET, looks, || rsx! { Example {} }, &[])
}

#[component]
fn Example() -> Element {
    let mut saved = use_signal(String::new);
    let items = use_signal(make_up_items);
    let title = message("example-car-add")?;

    rsx! {
        document::Title { "{title} - Dispatch-R" }
        h1 { {title} }
        p { role: "status", {saved} }
        CarForm {
            record: NEW_ID.parse()?,
            items,
            save: use_save(),
            on_saved: move |car: CarValues| {
                let mut args = FluentArgs::new();
                args.set("car", format!("{} {}", car.road_name, car.road_number));
                let text = message_with("example-car-saved", &args);
                saved.set(text.unwrap_or_else(|error| error.to_string()));
            },
            on_cancel: move |()| {
                let text = message("example-car-not-saved");
                saved.set(text.unwrap_or_else(|error| error.to_string()));
            },
        }
    }
}

fn use_save() -> Callback<CarChange, ChangeTask> {
    let mut refused = use_signal(Vec::new);
    use_callback(move |change: CarChange| -> ChangeTask {
        Box::pin(async move {
            Delay::new(SAVE_TIME).await;

            let CarChange::Add { now, .. } = change else {
                return Ok(());
            };

            let color = now.color;

            if refused.peek().contains(&color) {
                return Ok(());
            }

            refused.push(color.clone());
            Err(match color.as_str() {
                "Orange" => {
                    let item = CARS[1].0.parse().ok();
                    item.map(|item| ChangeProblem::RoadNumberInUse { item })
                }
                "Yellow" => {
                    let fields = ["road_number", "weight", "comment"].map(ToOwned::to_owned);
                    Some(ChangeProblem::RefusedValues {
                        fields: fields.to_vec(),
                    })
                }
                "Blue" => None,
                _ => return Ok(()),
            })
        })
    })
}

fn make_up_items() -> Vec<InventoryItem> {
    let cars = CARS.into_iter().zip(1..);
    let items = cars.map(|((id, road, number, type_name), index)| InventoryItem {
        id: id.parse().ok(),
        keys: ItemKeys::Car(RecordKeys::Equipment(index.to_string())),
        dcc_unreadable: false,
        road_number: RoadNumber::with_base(number),
        label_code: Some(format!("{index:04}")),
        needs_label_code: false,
        place: None,
        role: None,
        shop: None,
        details: ModelDetails {
            common: CommonDetails {
                road_name: road.to_owned(),
                full_road_number: number.to_owned(),
                comment: format!("{index:04} Bent step"),
                ..CommonDetails::default()
            },
            type_name: type_name.to_owned(),
            ..ModelDetails::default()
        },
    });
    items.collect()
}
