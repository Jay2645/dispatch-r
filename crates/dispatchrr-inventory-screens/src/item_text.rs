//! Finds the text for each column of the equipment list.

use dispatchrr_core::{FluentArgs, MessageError};
use dispatchrr_equipment::{InventoryItem, ItemPlace, Role, ShopState};
use dispatchrr_web_shell::words::{message, message_with};

/// Returns the road name and number of an item, such as `ATSF 12345`.
pub(crate) fn name(item: &InventoryItem) -> String {
    // Leave out the label code here. The Label column shows the code.
    let number = match item.road_number.code {
        Some(_) => &item.road_number.base,
        None => &item.details.full_road_number,
    };

    match (number.as_str(), item.dcc_key()) {
        // If a person left the number out, show the key of the DCC record. No
        // two DCC records have the same key.
        ("", Some(dcc_key)) => dcc_key.to_owned(),
        _ => format!("{} {number}", item.details.road_name)
            .trim()
            .to_owned(),
    }
}

/// Returns the code on the item's label, such as `0042`. If the item has a
/// number in its set, the number goes after the code, as in `0042-1`.
pub(crate) fn label_code(item: &InventoryItem) -> Option<String> {
    let code = item.label_code.as_ref()?;

    match &item.road_number.item_number {
        Some(number) => Some(format!("{code}-{number}")),
        None => Some(code.clone()),
    }
}

/// Describes where the item is, such as `Storage bin 1 › Case A1`.
///
/// TODO: If a person puts a car in the shop and does not enter where the car is
/// now, show its earlier place as the place before the shop. People can then
/// look for the car there. The server has to save the earlier place first.
pub(crate) fn place(item: &InventoryItem) -> Result<String, MessageError> {
    let place = match &item.place {
        Some(place) => path(place)?,
        None if item.details.location_unknown => return message("inventory-place-unknown"),
        None => return message("inventory-no-place"),
    };

    if !item.details.location_unknown {
        return Ok(place);
    }

    let mut args = FluentArgs::new();
    args.set("place", place);
    message_with("inventory-last-place", &args)
}

fn path(place: &ItemPlace) -> Result<String, MessageError> {
    let mut path = place.place.name.clone();

    for outside in &place.inside {
        let mut args = FluentArgs::new();
        args.set("outside", outside.name.as_str());
        args.set("inside", path);
        path = message_with("inventory-place-inside", &args)?;
    }

    Ok(path)
}

/// Lists what a person should know about an item, such as `Out of service`.
pub(crate) fn remarks(item: &InventoryItem) -> Result<Vec<String>, MessageError> {
    let mut remarks = Vec::new();

    match &item.shop {
        Some(ShopState::Fault(shop) | ShopState::Stage(shop) | ShopState::Other(shop)) => {
            let mut args = FluentArgs::new();
            args.set("shop", shop.place.name.as_str());

            let remark = if item.details.location_unknown {
                message_with("inventory-last-in-the-shop", &args)?
            } else {
                message_with("inventory-in-the-shop", &args)?
            };

            remarks.push(remark);
        }
        // Some people mark every item in storage as out of service. A remark on
        // each of those items would hide the remarks that need attention.
        None if item.role == Some(Role::Storage) => {}
        None if item.details.out_of_service => remarks.push(message("inventory-out-of-service")?),
        None => {}
    }

    if item.dcc_unreadable {
        remarks.push(message("inventory-dcc-unreadable")?);
    }

    if item.is_unpaired() {
        remarks.push(match item.dcc_key() {
            Some(_) => message("inventory-only-dcc-record")?,
            None => message("inventory-no-dcc-record")?,
        });
    }

    Ok(remarks)
}
