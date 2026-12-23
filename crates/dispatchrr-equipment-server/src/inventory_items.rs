//! Lists a layout's cars and locomotives for the Find screen. The rules are in
//! sections 1, 3, and 5 of `docs/architecture/0005-inventory.md`.

use std::collections::HashSet;

use dispatchrr_equipment::{
    DccRecord, EquipmentRecord, InventoryItem, ItemEntry, ItemKeys, ItemPlace, ItemReading,
    LabelCodes, LayoutSettings, LocomotiveEntry, PlaceLookup, RoadNumber, Sides,
    link_engines_to_roster,
};

use crate::LayoutRecords;

impl LayoutRecords<'_> {
    /// Returns the cars, the locomotives in Operations, and then the ones that
    /// are only in the roster. Pass `None` if nobody has confirmed the settings
    /// yet. The roles, label codes, and shop states are then left out.
    pub fn inventory_items(&self, settings: Option<&LayoutSettings>) -> Vec<InventoryItem> {
        let places = self.places();
        let places = PlaceLookup::new(&places);
        let cars = equipment_items(self.car_records(), ItemKeys::Car, &places, settings);
        let locomotives = self.locomotive_records();
        let mut engines = equipment_items(locomotives, engine_keys, &places, settings);
        let roster = dcc_items(self.dcc_records(), &places, settings);
        let only_in_roster = link_to_roster(&mut engines, roster);
        cars.into_iter()
            .chain(engines)
            .chain(only_in_roster)
            .collect()
    }
}

fn engine_keys(equipment: String) -> ItemKeys {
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
fn link_to_roster(engines: &mut [InventoryItem], roster: Vec<InventoryItem>) -> Vec<InventoryItem> {
    let links = link_engines_to_roster(&locomotive_entries(engines), &locomotive_entries(&roster));

    for link in &links {
        let engine = engines.get_mut(link.engine);
        let entry = roster.get(link.roster_entry);

        if let (Some(engine), Some(entry)) = (engine, entry) {
            add_roster_details(engine, entry);
        }
    }

    let linked: HashSet<_> = links.iter().map(|link| link.roster_entry).collect();
    let entries = roster.into_iter().enumerate();
    entries
        .filter(|(index, _)| !linked.contains(index))
        .map(|(_, item)| item)
        .collect()
}

// Some locomotives have a label code only in the roster. If Operations has no
// code, we use the one from the roster.
fn add_roster_details(engine: &mut InventoryItem, entry: &InventoryItem) {
    if let (ItemKeys::Locomotive(Sides::Equipment(equipment)), Some(dcc)) =
        (&engine.keys, entry.dcc_key())
    {
        engine.keys = ItemKeys::Locomotive(Sides::Both {
            equipment: equipment.clone(),
            dcc: dcc.to_owned(),
        });
    }

    if engine.label_code.is_none() {
        engine.label_code.clone_from(&entry.label_code);
    }

    engine.needs_label_code &= engine.label_code.is_none();
}

fn locomotive_entries(items: &[InventoryItem]) -> Vec<LocomotiveEntry<'_>> {
    let entries = items.iter().map(|item| LocomotiveEntry {
        road: &item.road_name,
        number: &item.full_road_number,
        parts: &item.road_number,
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
