//! Lists a layout's cars and locomotives for the Find screen. The rules are in
//! sections 1, 3, and 5 of `docs/architecture/0005-inventory.md`.

use std::collections::HashSet;

use dispatchrr_equipment::{
    EquipmentType, InventoryItem, ItemEntry, ItemPlace, ItemReading, LabelCodes, LayoutSettings,
    ListedIn, LocomotiveEntry, NamedPlace, PlaceLookup, RoadNumber, Role, ShopState,
    link_engines_to_roster,
};
use jmri_records::RosterEntry;

use crate::LayoutRecords;
use crate::layout_records::PlacedItem;

impl LayoutRecords<'_> {
    /// Returns the cars, the locomotives in Operations, and then the ones that
    /// are only in the roster. Pass `None` if nobody has confirmed the settings
    /// yet. The roles, label codes, and shop states are then left out.
    pub fn inventory_items(&self, settings: Option<&LayoutSettings>) -> Vec<InventoryItem> {
        let placed = self.placed_items();
        let operations = placed.iter().map(PlacedItem::entry);
        let entries: Vec<_> = operations
            .chain(self.roster.iter().map(entry_without_place))
            .collect();

        let mut readings = match settings {
            Some(settings) => settings.read_items(&entries, &PlaceLookup::new(&self.places())),
            None => entries.iter().map(read_without_settings).collect(),
        };

        let roster_readings = readings.split_off(placed.len());
        let mut cars: Vec<_> = placed.iter().zip(readings).map(inventory_item).collect();
        let mut engines = cars.split_off(self.cars.len());
        let roster = self.roster.iter().zip(roster_readings).map(roster_item);
        let only_in_roster = link_to_roster(&mut engines, roster.collect());
        cars.into_iter()
            .chain(engines)
            .chain(only_in_roster)
            .collect()
    }
}

fn entry_without_place(entry: &RosterEntry) -> ItemEntry<'_> {
    ItemEntry {
        place: None,
        road_number: &entry.road_number,
        comment: &entry.comment,
    }
}

// Finds the locomotives that are in both Operations and the roster, and fills
// in their roster ID and label code. Returns the roster entries that are left
// over.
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
    if let Some(id) = entry.roster_id() {
        engine.listed_in = ListedIn::Both(id.to_owned());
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

fn inventory_item((item, reading): (&PlacedItem<'_>, ItemReading)) -> InventoryItem {
    let record = item.record;
    let (place, shop) = place_and_shop(item, reading.role);

    InventoryItem {
        equipment: item.equipment,
        listed_in: ListedIn::Operations,
        road_name: record.road_name.clone(),
        full_road_number: record.road_number.clone(),
        type_name: record.type_name.clone(),
        needs_label_code: reading.needs_label_code(),
        road_number: reading.road_number,
        label_code: reading.label_code,
        place,
        location_unknown: record.location_unknown,
        role: reading.role,
        shop,
        out_of_service: record.out_of_service,
        owner: record.owner.clone(),
        color: record.color.clone(),
        comment: record.comment.clone(),
    }
}

fn roster_item((entry, reading): (&RosterEntry, ItemReading)) -> InventoryItem {
    InventoryItem {
        equipment: EquipmentType::Locomotive,
        listed_in: ListedIn::Roster(entry.id.clone()),
        road_name: entry.road_name.clone(),
        full_road_number: entry.road_number.clone(),
        type_name: String::new(),
        needs_label_code: reading.needs_label_code(),
        road_number: reading.road_number,
        label_code: reading.label_code,
        place: None,
        location_unknown: false,
        role: reading.role,
        shop: None,
        out_of_service: false,
        owner: entry.owner.clone(),
        color: String::new(),
        comment: entry.comment.clone(),
    }
}

fn place_and_shop(
    item: &PlacedItem<'_>,
    role: Option<Role>,
) -> (Option<ItemPlace>, Option<ShopState>) {
    let place = item_place(item);
    let track = place.as_ref().and_then(|place| place.track.clone());

    match (role, track) {
        (None | Some(Role::Layout | Role::Storage), _) => (place, None),
        (Some(Role::Fault), Some(track)) => (None, Some(ShopState::Fault(track))),
        (Some(Role::Stage), Some(track)) => (None, Some(ShopState::Stage(track))),
        (Some(Role::Shop | Role::Fault | Role::Stage), _) => (None, place.map(ShopState::Other)),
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
