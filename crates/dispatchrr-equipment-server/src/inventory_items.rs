//! Lists a layout's cars and locomotives for the Find screen. The rules are in
//! section 1 of `docs/architecture/0005-inventory.md`.

use dispatchrr_equipment::{
    InventoryItem, ItemEntry, ItemPlace, ItemReading, LabelCodes, LayoutSettings, NamedPlace,
    RoadNumber,
};

use crate::LayoutRecords;
use crate::layout_records::PlacedItem;

impl LayoutRecords<'_> {
    /// Returns all the cars and then all the locomotives. Pass `None` if nobody
    /// has confirmed the settings yet. The roles and label codes are then left
    /// out.
    pub fn inventory_items(&self, settings: Option<&LayoutSettings>) -> Vec<InventoryItem> {
        let items = self.placed_items();
        let entries: Vec<_> = items.iter().map(PlacedItem::entry).collect();

        let readings = match settings {
            Some(settings) => settings.read_items(&entries),
            None => entries.iter().map(read_without_settings).collect(),
        };

        items.iter().zip(readings).map(inventory_item).collect()
    }
}

fn read_without_settings(item: &ItemEntry<'_>) -> ItemReading {
    ItemReading {
        role: None,
        label_codes: LabelCodes::Unused,
        label_code: None,
        road_number: RoadNumber::with_base(item.road_number),
    }
}

fn inventory_item((item, reading): (&PlacedItem<'_>, ItemReading)) -> InventoryItem {
    let record = item.record;

    InventoryItem {
        equipment: item.equipment,
        road_name: record.road_name.clone(),
        full_road_number: record.road_number.clone(),
        type_name: record.type_name.clone(),
        needs_label_code: reading.needs_label_code(),
        road_number: reading.road_number,
        label_code: reading.label_code,
        place: item_place(item),
        location_unknown: record.location_unknown,
        role: reading.role,
        out_of_service: record.out_of_service,
        owner: record.owner.clone(),
        color: record.color.clone(),
        comment: record.comment.clone(),
    }
}

fn item_place(item: &PlacedItem<'_>) -> Option<ItemPlace> {
    let location = item.location?;
    let track = item.track.map(|track| named_place(&track.id, &track.name));

    Some(ItemPlace {
        location: named_place(&location.id, &location.name),
        track,
    })
}

fn named_place(id: &str, name: &str) -> NamedPlace {
    NamedPlace {
        id: id.to_owned(),
        name: name.to_owned(),
    }
}
