//! Lists a layout's cars and locomotives for the Find screen. The rules are in
//! sections 1, 3, and 5 of `docs/architecture/0005-inventory.md`.

use std::collections::HashSet;

use dispatchrr_equipment::{
    DccRecord, EquipmentRecord, InventoryItem, ItemEntry, ItemKeys, ItemPlace, ItemReading,
    LabelCodes, LayoutSettings, LocomotiveEntry, PlaceLookup, RoadNumber, Sides, link_locomotives,
};

use crate::LayoutRecords;

impl LayoutRecords<'_> {
    /// Lists the cars and then the locomotives. Locomotives with only a DCC
    /// record are at the end. If nobody has confirmed the settings, pass
    /// `None`. The list then has no roles, label codes, or shop states.
    pub fn inventory_items(&self, settings: Option<&LayoutSettings>) -> Vec<InventoryItem> {
        let places = self.places();
        let places = PlaceLookup::new(&places);
        let cars = equipment_items(self.car_records(), ItemKeys::Car, &places, settings);
        let equipment = self.locomotive_records();
        let mut locomotives = equipment_items(equipment, locomotive_keys, &places, settings);
        let dcc = dcc_items(self.dcc_records(), &places, settings);
        let only_dcc = link_sides(&mut locomotives, dcc);
        cars.into_iter()
            .chain(locomotives)
            .chain(only_dcc)
            .collect()
    }
}

fn locomotive_keys(equipment: String) -> ItemKeys {
    ItemKeys::Locomotive(Sides::Equipment(equipment))
}

fn equipment_items(
    records: Vec<EquipmentRecord>,
    keys: fn(String) -> ItemKeys,
    places: &PlaceLookup<'_>,
    settings: Option<&LayoutSettings>,
) -> Vec<InventoryItem> {
    let readings = read_all(records.iter(), places, settings);
    let items = records.into_iter().zip(readings);
    items
        .map(|(record, reading)| equipment_item(record, keys, reading, places, settings))
        .collect()
}

fn dcc_items(
    records: Vec<DccRecord>,
    places: &PlaceLookup<'_>,
    settings: Option<&LayoutSettings>,
) -> Vec<InventoryItem> {
    let readings = read_all(records.iter(), places, settings);
    records.into_iter().zip(readings).map(dcc_item).collect()
}

fn read_all<'a>(
    records: impl Iterator<Item = impl Into<ItemEntry<'a>>>,
    places: &PlaceLookup<'_>,
    settings: Option<&LayoutSettings>,
) -> Vec<ItemReading> {
    let entries: Vec<_> = records.map(Into::into).collect();

    match settings {
        Some(settings) => settings.read_items(&entries, places),
        None => entries.iter().map(read_without_settings).collect(),
    }
}

// Finds the DCC record of each locomotive, and fills in the DCC key and label
// code. Returns the locomotives that have only a DCC record.
fn link_sides(locomotives: &mut [InventoryItem], dcc: Vec<InventoryItem>) -> Vec<InventoryItem> {
    let equipment_entries = locomotive_entries(locomotives);
    let links = link_locomotives(&equipment_entries, &locomotive_entries(&dcc), true);

    for link in &links.pairs {
        let locomotive = locomotives.get_mut(link.equipment);
        let entry = dcc.get(link.dcc);

        if let (Some(locomotive), Some(entry)) = (locomotive, entry) {
            add_dcc_details(locomotive, entry);
        }
    }

    let linked: HashSet<_> = links.pairs.iter().map(|link| link.dcc).collect();
    let entries = dcc.into_iter().enumerate();
    entries
        .filter(|(index, _)| !linked.contains(index))
        .map(|(_, item)| item)
        .collect()
}

// Some locomotives have a label code only in the DCC record. If the equipment
// record has no label code, we use the code from the DCC record.
fn add_dcc_details(locomotive: &mut InventoryItem, entry: &InventoryItem) {
    if let (ItemKeys::Locomotive(Sides::Equipment(equipment)), Some(dcc)) =
        (&locomotive.keys, entry.dcc_key())
    {
        locomotive.keys = ItemKeys::Locomotive(Sides::Both {
            equipment: equipment.clone(),
            dcc: dcc.to_owned(),
        });
    }

    if locomotive.label_code.is_none() {
        locomotive.label_code.clone_from(&entry.label_code);
    }

    locomotive.needs_label_code &= locomotive.label_code.is_none();
}

fn locomotive_entries(items: &[InventoryItem]) -> Vec<LocomotiveEntry<'_>> {
    let entries = items.iter().map(|item| LocomotiveEntry {
        road: &item.road_name,
        number: &item.full_road_number,
        parts: &item.road_number,
        dcc_key: item.dcc_key(),
    });
    entries.collect()
}

fn read_without_settings(item: &ItemEntry<'_>) -> ItemReading {
    ItemReading {
        role: None,
        label_codes: LabelCodes::Unused,
        label_code: None,
        road_number: RoadNumber::with_base(item.road_number),
    }
}

fn equipment_item(
    record: EquipmentRecord,
    keys: fn(String) -> ItemKeys,
    reading: ItemReading,
    places: &PlaceLookup<'_>,
    settings: Option<&LayoutSettings>,
) -> InventoryItem {
    let key = record.place.as_deref();
    let place = key.and_then(|key| ItemPlace::find(key, places));
    let shop = key.and_then(|key| settings?.shop_state(key, places));

    InventoryItem {
        keys: keys(record.key),
        road_name: record.road_name,
        full_road_number: record.road_number,
        type_name: record.type_name,
        needs_label_code: reading.needs_label_code(),
        road_number: reading.road_number,
        label_code: reading.label_code,
        place: place.filter(|_| shop.is_none()),
        location_unknown: record.location_unknown,
        role: reading.role,
        shop,
        out_of_service: record.out_of_service,
        owner: record.owner,
        color: record.color,
        comment: record.comment,
    }
}

fn dcc_item((record, reading): (DccRecord, ItemReading)) -> InventoryItem {
    InventoryItem {
        keys: ItemKeys::Locomotive(Sides::Dcc(record.key)),
        road_name: record.road_name,
        full_road_number: record.road_number,
        type_name: String::new(),
        needs_label_code: reading.needs_label_code(),
        road_number: reading.road_number,
        label_code: reading.label_code,
        place: None,
        location_unknown: false,
        role: reading.role,
        shop: None,
        out_of_service: false,
        owner: record.owner,
        color: String::new(),
        comment: record.comment,
    }
}
