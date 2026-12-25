//! These tests delete cars from a car file. The expected text comes from "A
//! changed car or locomotive" and "How [JMRI](https://www.jmri.org/) lays out
//! the Operations files" in `docs/reference/jmri-inventory-files.md`.

mod car_file;

use car_file::{FILE, car_ids, line};
use jmri_records::{CarEditError, delete_cars};

/// Returns the made-up car file with extra cars added before `UP7`.
fn file_with(cars: &str) -> String {
    FILE.replace(r#"<car id="UP7""#, &format!(r#"{cars}<car id="UP7""#))
}

fn deleted_from(file: &str, keys: &[&str]) -> Result<String, CarEditError> {
    delete_cars(file.as_bytes(), keys)
}

#[test]
fn a_deleted_car_takes_only_its_own_entry_with_it() {
    let car = r#"    <car id="UP7" roadName="UP" roadNumber="7" type="Boxcar" length="40" outOfService="true" load="MT" />
"#;

    assert_eq!(deleted_from(FILE, &["UP7"]).unwrap(), FILE.replace(car, ""));
}

#[test]
fn deleting_the_lead_of_a_kernel_makes_the_next_car_the_lead() {
    let text = deleted_from(FILE, &["ATSF1"]).unwrap();

    assert_eq!(car_ids(&text), ["ATSF2", "UP7"]);
    assert!(
        line(&text, "ATSF2")
            .unwrap()
            .ends_with(r#"kernel="Pair" leadKernel="true" load="MT" />"#)
    );
}

#[test]
fn deleting_another_car_gives_no_car_the_lead() {
    for key in ["ATSF2", "UP7"] {
        let text = deleted_from(FILE, &[key]).unwrap();

        assert_eq!(text.matches("leadKernel").count(), 1, "{key}");
    }
}

#[test]
fn deleting_a_whole_kernel_gives_no_car_the_lead() {
    let text = deleted_from(FILE, &["ATSF1", "ATSF2"]).unwrap();

    assert_eq!(car_ids(&text), ["UP7"]);
    assert!(!text.contains("leadKernel"));
}

// The clones have the form in the committed `sample_train.jmri` layout, which
// JMRI saved. A clone is in a kernel of its own.
#[test]
fn deleting_the_lead_leaves_the_kernel_of_the_clones_alone() {
    let first = r#"<car id="ATSF1-(Clone)0001" roadName="ATSF" roadNumber="1-(Clone)0001" clone="true" kernel="Pair-(Clone)0001" leadKernel="true" />"#;
    let second = r#"<car id="ATSF2-(Clone)0001" roadName="ATSF" roadNumber="2-(Clone)0001" clone="true" kernel="Pair-(Clone)0001" />"#;
    // The entries stand in the order of their IDs, as JMRI sorts them.
    let file = file_with(&format!("{second}\n    ")).replace(
        r#"<car id="ATSF2" "#,
        &format!("{first}\n    <car id=\"ATSF2\" "),
    );
    let text = deleted_from(&file, &["ATSF1"]).unwrap();

    assert!(text.contains(first));
    assert!(text.contains(second));
    assert!(line(&text, "ATSF2").unwrap().contains("leadKernel"));
}

#[test]
fn a_lead_mark_on_a_car_in_no_kernel_gives_no_car_the_lead() {
    let file = file_with(
        r#"<car id="UP1" roadName="UP" roadNumber="1" leadKernel="true" />
    "#,
    );
    let text = deleted_from(&file, &["UP1"]).unwrap();

    assert_eq!(text.matches("leadKernel").count(), 1);
}

// JMRI keeps the first of two entries with one ID. If only that entry were
// deleted, JMRI would load the second entry.
#[test]
fn every_entry_of_a_deleted_car_is_deleted() {
    let file = file_with(
        r#"<car id="UP7" roadName="UP" roadNumber="7" comment="First" />
    "#,
    );
    let text = deleted_from(&file, &["UP7"]).unwrap();

    assert_eq!(car_ids(&text), ["ATSF1", "ATSF2"]);
}

// JMRI never loads the second entry, so its kernel has not lost a lead.
#[test]
fn a_second_entry_of_a_deleted_car_gives_no_car_the_lead() {
    let file = file_with(
        r#"<car id="UP1" roadName="UP" roadNumber="1" />
    <car id="UP1" roadName="UP" roadNumber="1" kernel="Three" leadKernel="true" />
    <car id="UP2" roadName="UP" roadNumber="2" kernel="Three" />
    "#,
    );
    let text = deleted_from(&file, &["UP1"]).unwrap();

    assert_eq!(car_ids(&text), ["ATSF1", "ATSF2", "UP2", "UP7"]);
    assert_eq!(text.matches("leadKernel").count(), 1);
}

// The IDs of two different cars can be the same, such as road `CN` number `W1`
// and road `CNW` number `1`. See `id` in the reference.
#[test]
fn another_car_with_the_same_id_stays() {
    let other = r#"<car id="CNW1" roadName="CNW" roadNumber="1" comment="Another car" />"#;
    let file = file_with(&format!(
        "<car id=\"CNW1\" roadName=\"CN\" roadNumber=\"W1\" />\n    {other}\n    "
    ));
    let text = deleted_from(&file, &["CNW1"]).unwrap();

    assert!(!text.contains(r#"roadName="CN""#));
    assert!(text.contains(other));
}

#[test]
fn two_kernels_each_get_a_new_lead() {
    let file = file_with(
        r#"<car id="UP1" roadName="UP" roadNumber="1" kernel="Three" leadKernel="true" />
    <car id="UP2" roadName="UP" roadNumber="2" kernel="Three" />
    "#,
    );
    let text = deleted_from(&file, &["ATSF1", "UP1"]).unwrap();

    assert_eq!(car_ids(&text), ["ATSF2", "UP2", "UP7"]);
    assert_eq!(text.matches(r#"leadKernel="true""#).count(), 2);
}

#[test]
fn a_car_can_be_deleted_from_right_after_the_new_lead() {
    let file = file_with(
        r#"<car id="UP1" roadName="UP" roadNumber="1" kernel="Three" />
    <car id="UP2" roadName="UP" roadNumber="2" kernel="Three" />
    <car id="UP3" roadName="UP" roadNumber="3" kernel="Three" leadKernel="true" />
    "#,
    );
    let text = deleted_from(&file, &["UP3", "UP2"]).unwrap();

    assert_eq!(car_ids(&text), ["ATSF1", "ATSF2", "UP1", "UP7"]);
    assert!(line(&text, "UP1").unwrap().contains("leadKernel"));
}

#[test]
fn a_new_lead_can_be_the_only_car_left() {
    let text = deleted_from(FILE, &["ATSF1", "UP7"]).unwrap();

    assert_eq!(car_ids(&text), ["ATSF2"]);
    assert!(line(&text, "ATSF2").unwrap().contains("leadKernel"));
}

// JMRI writes an emoji as a number. The expected text follows "How JMRI lays
// out the Operations files".
#[test]
fn an_emoji_on_the_new_lead_stays_a_number() {
    let file = FILE.replace(r#"comment="Old""#, r#"comment="&#x1f682;""#);
    let text = deleted_from(&file, &["ATSF1"]).unwrap();

    assert!(
        line(&text, "ATSF2")
            .unwrap()
            .contains(r#"comment="&#x1f682;""#)
    );
}

#[test]
fn a_missing_car_or_a_key_given_twice_is_refused() {
    for (keys, missing) in [(["UP7", "UP9"], "UP9"), (["UP7", "UP7"], "UP7")] {
        let result = delete_cars(FILE.as_bytes(), &keys);

        assert!(matches!(result, Err(CarEditError::NoSuchCar(key)) if key == missing));
    }
}

#[test]
fn a_new_lead_that_holds_other_entries_is_refused() {
    let file = file_with(
        r#"<car id="UP1" roadName="UP" roadNumber="1" kernel="Three" leadKernel="true" />
    <car id="UP2" roadName="UP" roadNumber="2" kernel="Three"><extra /></car>
    "#,
    );
    let result = delete_cars(file.as_bytes(), &["UP1"]);

    assert!(matches!(result, Err(CarEditError::HasChildren(key)) if key == "UP2"));
}
