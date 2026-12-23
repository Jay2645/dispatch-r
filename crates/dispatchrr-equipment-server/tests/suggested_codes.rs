//! This test checks the suggested label codes for a made-up layout.

use std::num::NonZeroU8;

use dispatchrr_equipment::LabelCodes;
use dispatchrr_equipment_server::LayoutRecords;
use jmri_records::{read_cars, read_locomotives};

// We need at least ten cars and locomotives to suggest where the label codes
// are. This layout has exactly ten: five cars and five locomotives.
#[test]
fn cars_and_locomotives_count_together() {
    let items = |element, numbers: [u8; 5]| {
        numbers
            .map(|number| {
                format!(r#"<{element} roadName="PHW" roadNumber="{number}-00{number}"/>"#)
            })
            .concat()
    };
    let cars = items("car", [20, 21, 22, 23, 24]);
    let cars = format!("<operations-config><cars>{cars}</cars></operations-config>");
    let locomotives = items("engine", [30, 31, 32, 33, 34]);
    let locomotives =
        format!("<operations-config><engines>{locomotives}</engines></operations-config>");
    let both = LayoutRecords {
        locations: &[],
        cars: &read_cars(cars.as_bytes()).unwrap().entries,
        locomotives: &read_locomotives(locomotives.as_bytes()).unwrap().entries,
        roster: &[],
    };
    let only_cars = LayoutRecords {
        locomotives: &[],
        ..both
    };

    let four = NonZeroU8::new(4).unwrap();
    let after_number = Some(LabelCodes::AfterRoadNumber(four));
    assert_eq!(both.suggest_codes().label_codes, after_number);
    assert_eq!(only_cars.suggest_codes().label_codes, None);
}
