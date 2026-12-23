//! These tests find the other names of railroads, tracks, and towns.

use alias_search::OtherNames;

// Makes a group that contains `first`, and then looks up `second`. Returns true
// if the lookup finds the group.
fn same_name(first: &str, second: &str) -> bool {
    OtherNames::new([[first, "marker"]]).of(second) == ["marker"]
}

#[test]
fn names_with_the_same_plain_words_are_the_same_name() {
    let pairs = [
        ("SD40-2", "sd 40-2"),
        ("SD-40-2", "SD40-2"),
        ("B&O", "B. & O."),
        ("B&O", "BO"),
        ("C & NW", "c&nw"),
        ("St. Louis", "St Louis"),
        ("Pennsylvania\u{2019}s", "pennsylvanias"),
        ("3.4", "3 4"),
        ("Köln", "Ko\u{308}ln"),
        ("Łódź", "LODZ"),
        ("Straße", "strasse"),
        ("Орёл", "орел"),
        ("C. & N. W.", "C&NW"),
        ("A. T. & S. F.", "ATSF"),
        ("C. B. & Q.", "CB&Q"),
        ("D. & R. G. W.", "D&RGW"),
        ("B &O", "B&O"),
        ("B& O", "B&O"),
        ("Track 1½", "Track 1 1-2"),
        ("Track １２", "Track 12"),
        ("Track ١٢", "Track 12"),
        ("Track A & B", "Track AB"),
        ("Chicago & N. W.", "Chicago NW"),
        ("A.T. & S.F.", "ATSF"),
        ("A.T. & S.F.", "A. T. & S. F."),
        ("Chicago & N.W.", "Chicago NW"),
        ("Ξάνθη", "ξάνθη"),
        ("Євпаторія", "євпаторія"),
        ("ΟΔΟΣ", "οδοσ"),
        ("ΟΔΟΣ", "οδος"),
    ];

    for (first, second) in pairs {
        assert!(same_name(first, second), "{first:?} and {second:?}");
    }
}

#[test]
fn names_with_other_words_are_other_names() {
    let pairs = [
        ("Track 3&4", "Track 34"),
        ("Track 1 & 2", "Track 12"),
        ("Track 3.4", "Track 34"),
        ("Track A", "Track B"),
        ("SD40-2", "SD402"),
        ("Baltimore & Ohio", "Baltimoreohio"),
        ("東京", "動京"),
        ("代々木", "代木"),
        ("代々木", "代 木"),
        ("Track 3..4", "Track 34"),
        ("Track 3.&4", "Track 34"),
        ("Track 1½", "Track 112"),
        ("3 & 4", "34"),
        ("東京", "京"),
        ("", " - "),
    ];

    for (first, second) in pairs {
        assert!(!same_name(first, second), "{first:?} and {second:?}");
    }
}

#[test]
fn every_other_name_of_the_group_is_given() {
    let names = OtherNames::new([
        ["ATSF", "Santa Fe", "Atchison, Topeka & Santa Fe"],
        ["B&O", "Baltimore", ""],
    ]);
    assert_eq!(
        names.of("SANTA fé"),
        ["ATSF", "Atchison, Topeka & Santa Fe"]
    );
    assert_eq!(names.of("B & O"), ["Baltimore"]);
}

#[test]
fn a_name_in_two_groups_gives_the_others_of_both_once() {
    let names = OtherNames::new([
        vec!["Rock", "RI", "rock", "X"],
        vec!["rock", "RI", "Rock Island"],
    ]);
    assert_eq!(names.of("Rock"), ["RI", "X", "Rock Island"]);
}

#[test]
fn an_unknown_or_empty_name_has_no_other_names() {
    let names = OtherNames::new([["ATSF", "Santa Fe", ""]]);
    assert_eq!(names.of("Union Pacific"), Vec::<&str>::new());
    assert_eq!(names.of(""), Vec::<&str>::new());
}
