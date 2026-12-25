//! These tests search for railroads by the names that railroaders use.

use std::collections::HashSet;

use alias_search::{OtherNames, SearchList, words};

// The tests search a small list of made-up cars. These are the reporting marks
// on those cars.
const MARKS: [&str; 22] = [
    "AMTK", "ATSF", "BNSF", "BO", "CBQ", "CN", "CNW", "CP", "CSXT", "DRGW", "LN", "MILW", "NIWX",
    "NKP", "NS", "NYC", "PRR", "RI", "SOO", "SP", "UP", "WE",
];

// Returns the reporting marks of the cars that the search finds.
fn cars_found(typed: &str) -> Vec<&'static str> {
    let names = OtherNames::new(railroad_names::groups());
    let cars = SearchList::new(MARKS.map(|mark| {
        let mut texts = names.of(mark);
        texts.push(mark);
        texts
    }));
    let found = cars.find(typed);
    let marks = found.iter().filter_map(|position| MARKS.get(*position));
    marks.copied().collect()
}

#[test]
fn a_name_finds_the_cars_of_its_railroad() {
    let searches = [
        ("Amtrak", "AMTK"),
        ("Burlington Northern", "BNSF"),
        ("Baltimore & Ohio", "BO"),
        ("Baltimore and Ohio", "BO"),
        ("Burlington Route", "CBQ"),
        ("Canadian National", "CN"),
        ("Chicago & North Western", "CNW"),
        ("Canadian Pacific", "CP"),
        ("CPR", "CP"),
        ("CSX Transportation", "CSXT"),
        ("Rio Grande", "DRGW"),
        ("Louisville and Nashville", "LN"),
        ("Milwaukee Road", "MILW"),
        ("Northern Illinois and Wisconsin", "NIWX"),
        ("Nickel Plate", "NKP"),
        ("Norfolk Southern", "NS"),
        ("New York Central", "NYC"),
        ("Pennsy", "PRR"),
        ("Rock Island", "RI"),
        ("Soo Line", "SOO"),
        ("Espee", "SP"),
        ("Union Pacific", "UP"),
        ("W&LE", "WE"),
    ];

    for (typed, mark) in searches {
        assert_eq!(cars_found(typed), [mark], "{typed:?}");
    }
}

#[test]
fn santa_fe_finds_both_railroads_with_that_name() {
    assert_eq!(cars_found("Santa Fe"), ["ATSF", "BNSF"]);
}

#[test]
fn both_spellings_of_norfolk_and_western_give_its_reporting_mark() {
    let names = OtherNames::new(railroad_names::groups());

    for name in ["Norfolk and Western Railway", "Norfolk & Western Railway"] {
        assert!(names.of(name).contains(&"NW"), "{name:?}");
    }
}

#[test]
fn the_marks_of_a_railroad_are_listed_without_its_short_other_names() {
    let marks: Vec<_> = railroad_names::reporting_marks().collect();

    for railroad in [&["AMTK", "AMTZ"][..], &["CP", "CPAA"], &["CN"], &["LI"]] {
        assert!(
            marks.iter().any(|listed| listed == railroad),
            "{railroad:?}"
        );
    }
}

#[test]
fn every_name_with_an_ampersand_is_also_known_with_and() {
    let names = OtherNames::new(railroad_names::groups());

    for group in railroad_names::groups() {
        let mark = words(&group[0]);

        for name in group.iter().filter(|name| name.contains('&')) {
            let with_and = name.replace('&', " and ");
            let listed = names.of(&with_and);
            assert!(
                listed.iter().any(|other| words(other) == mark),
                "{with_and:?}"
            );
        }
    }
}

#[test]
fn every_line_of_the_file_has_two_names_or_more_and_no_repeats() {
    let file = include_str!("../names.txt").replace(" & ", " and ");

    for line in file.lines().filter(|line| !line.starts_with('#')) {
        let names: Vec<_> = line.split(" | ").map(str::to_lowercase).collect();
        let different: HashSet<_> = names.iter().collect();
        assert!(names.len() >= 2, "{line:?} has only one name");
        assert_eq!(different.len(), names.len(), "{line:?} repeats a name");
    }
}
