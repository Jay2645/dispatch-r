//! Lists equipment from made-up [JMRI](https://www.jmri.org/) files.

use dispatchrr_equipment::{ItemKeys, Sides};
use dispatchrr_equipment_server::LayoutRecords;
use jmri_records::{read_cars, read_locations, read_locomotives, read_roster};

const LOCATIONS: &[u8] = br#"<operations-config><locations>
    <location id="1" name="Pine Hollow"/></locations></operations-config>"#;
const CARS: &[u8] = br#"<operations-config><cars>
    <car roadName="PHW" roadNumber="100" locationId="1"/></cars></operations-config>"#;
const LOCOMOTIVES: &[u8] = br#"<operations-config><engines>
    <engine roadName="PHW" roadNumber="10" locationId="1"/></engines></operations-config>"#;
const ROSTER: &[u8] = br#"<roster-config><roster>
    <locomotive id="Old 10" roadName="PHW" roadNumber="10"/></roster></roster-config>"#;

#[test]
fn a_layout_lists_its_cars_and_locomotives_with_their_keys_and_places() {
    let records = LayoutRecords {
        locations: &read_locations(LOCATIONS).unwrap(),
        cars: &read_cars(CARS).unwrap().entries,
        locomotives: &read_locomotives(LOCOMOTIVES).unwrap().entries,
        roster: &read_roster(ROSTER).unwrap(),
    };
    let items = records.inventory_items(None);

    let [equipment, dcc] = ["PHW10", "Old 10"].map(str::to_owned);
    let pair = ItemKeys::Locomotive(Sides::Both { equipment, dcc });
    assert_eq!(items[0].keys, ItemKeys::Car("PHW100".to_owned()));
    assert_eq!(items[1].keys, pair);

    for item in items {
        assert_eq!(item.place.unwrap().place.name, "Pine Hollow");
    }
}
