//! Looks up models in a table with made-up rows, and in the built-in table.

use std::error::Error;

use dispatchrr_equipment::{CarFacts, Couplers, Describes, ModelMatch, ModelToLookUp, SourcePage};
use dispatchrr_model_lookup::OwnTable;

const REEFER: &str = "type = 'Reefer'\ndescribes = 'real'\nroad = 'ATSF'\nfirst_number = 100\n\
    last_number = 199\nfeet = 45.2\ncouplers = 'included'";

// Adds the values that every row needs.
fn row(values: &str) -> String {
    let mut text = format!(
        "[[length]]\n{values}\nsource = 'Made-up page'\nurl = 'https://trains.example/cars'\n\
         read_on = '2026-12-31'\nchecked = false\nnote = 'Made up'\n"
    );

    if !values.contains("units") {
        text += "units = 1\n";
    }

    text
}

fn model(road: &str, number: &str) -> ModelToLookUp {
    ModelToLookUp {
        road_name: road.to_owned(),
        road_number: number.to_owned(),
    }
}

fn lengths(table: &OwnTable, road: &str, number: &str) -> Vec<u32> {
    let matches = table.find(&model(road, number));
    matches.iter().map(|found| found.body_feet).collect()
}

#[test]
fn a_road_number_finds_the_car() {
    let table = OwnTable::read(&row(REEFER)).unwrap();

    for (road, number) in [
        ("ATSF", "100"),
        (" atsf ", "199"),
        ("Santa Fe", "150"),
        ("ATSF", "150-2"),
    ] {
        assert_eq!(lengths(&table, road, number), [42], "{road} {number}");
    }

    for (road, number) in [
        ("ATSF", "99"),
        ("ATSF", "200"),
        ("ATSF", "15B"),
        ("ATSF", ""),
        ("SP", "150"),
        ("", "150"),
    ] {
        assert!(lengths(&table, road, number).is_empty(), "{road} {number}");
    }
}

#[test]
fn a_match_has_the_facts_of_its_row() {
    let table = OwnTable::read(&row(&format!("{REEFER}\nbuilt = 1955"))).unwrap();
    let expected = ModelMatch {
        facts: CarFacts {
            car_type: "Reefer".to_owned(),
            describes: Describes::RealCar,
            maker: None,
            catalog_number: None,
            scale: None,
            units: 1,
            built: Some(1955),
        },
        road_name: Some("ATSF".to_owned()),
        road_numbers: Some((100, 199)),
        body_feet: 42,
        page: SourcePage {
            name: "Made-up page".to_owned(),
            address: "https://trains.example/cars".to_owned(),
            couplers: Couplers::Included,
        },
    };
    assert_eq!(table.find(&model("ATSF", "150")), [expected]);
}

// The couplers of a car are 4 feet long together. A length that is not whole is
// rounded up.
#[test]
fn only_couplers_that_the_page_includes_are_taken_off() {
    for (couplers, feet, body) in [
        ("included", 59.0, 55),
        ("included", 58.17, 55),
        ("not_included", 55.0, 55),
        ("not_stated", 55.1, 56),
    ] {
        let values = REEFER
            .replace("'included'", &format!("'{couplers}'"))
            .replace("45.2", &feet.to_string());
        let table = OwnTable::read(&row(&values)).unwrap();
        assert_eq!(lengths(&table, "ATSF", "150"), [body], "{couplers}");
    }
}

// A railroad can use a number again for another car.
#[test]
fn two_cars_with_the_same_number_are_both_found() {
    let rows = ["52", "44.5"].map(|feet| row(&REEFER.replace("45.2", feet)));
    let table = OwnTable::read(&rows.concat()).unwrap();
    assert_eq!(lengths(&table, "ATSF", "150"), [41, 48]);
}

#[test]
fn a_table_with_a_mistake_is_refused() {
    let kind = "type = 'Boxcar'\ndescribes = 'type'\nfeet = 55.0\ncouplers = 'not_stated'";
    let good = row(kind);
    let changed = |old, new| good.replace(old, new);
    let with = |line: &str| format!("{good}{line}\n");
    let numbers = "road = 'SP'\nfirst_number = 9\nlast_number = 9";

    for text in [
        good.clone(),
        changed("55.0", "10"),
        changed("55.0", "500"),
        with(numbers),
        with("road = 'SP'"),
    ] {
        assert!(OwnTable::read(&text).is_ok(), "{text}");
    }

    let mistakes = [
        (changed("https:", "javascript:"), "https://"),
        (changed("Made-up page", " "), "no name"),
        (changed("55.0", "9.9"), "cannot be right"),
        (changed("55.0", "500.1"), "cannot be right"),
        (changed("55.0", "nan"), "cannot be right"),
        (with("first_number = 1"), "a range needs"),
        (with("road = 'SP'\nlast_number = 1"), "a range needs"),
        (with("first_number = 1\nlast_number = 1"), "a range needs"),
        (
            with("road = 'SP'\nfirst_number = 9\nlast_number = 1"),
            "a range needs",
        ),
        (changed("'type'", "'real'"), "range of numbers"),
        (changed("'type'", "'model'") + "scale = 'N'", "a maker"),
        (changed("'type'", "'model'") + "maker = 'A'", "a maker"),
        (changed("note = 'Made up'", ""), "`note`"),
        (changed("units = 1", ""), "`units`"),
        (changed("not_stated", "maybe"), "maybe"),
        (with("extra = 1"), "unknown name"),
    ];

    for (text, reason) in mistakes {
        let error = OwnTable::read(&text).unwrap_err().to_string();
        assert!(error.contains(reason), "{error}");
    }
}

// The expected values are on the page that the row names.
#[test]
fn the_built_in_table_knows_a_boxcar() {
    let table = OwnTable::built_in().unwrap();
    assert_eq!(lengths(&table, "WP", "36011"), [52]);
    assert_eq!(lengths(&table, "Western Pacific Railroad", "36011"), [52]);
}

#[test]
fn an_unreadable_table_names_the_cause() {
    let error = OwnTable::read("[[length]").unwrap_err();
    let cause = error.source().unwrap().to_string();
    assert!(cause.contains("line 1"), "{cause}");

    let bad_row = row(REEFER).replace("45.2", "0");
    assert!(OwnTable::read(&bad_row).unwrap_err().source().is_none());
}

// A person who types the name of a railroad finds a row only if the row has the
// reporting mark. One of these railroads is not in the list of railroads.
#[test]
fn the_built_in_table_has_reporting_marks() {
    let table: toml::Table = toml::from_str(include_str!("../data/lengths.toml")).unwrap();
    let rows = table["length"].as_array().unwrap();
    let marks: Vec<_> = railroad_names::reporting_marks().flatten().collect();
    let roads: Vec<_> = rows
        .iter()
        .filter_map(|row| row.get("road")?.as_str())
        .collect();

    for road in roads {
        assert!(marks.contains(&road) || road == "Downeast Scenic", "{road}");
    }
}
