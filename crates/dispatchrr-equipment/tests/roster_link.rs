//! These tests link short lists of engines and roster entries. Each entry is
//! written as a road name, a space, and a road number.

use std::num::NonZeroU8;

use dispatchrr_equipment::{
    CopyForm, LocomotiveEntry, RoadNumber, RoadNumberSettings, link_engines_to_roster,
};

const SETTINGS: RoadNumberSettings = RoadNumberSettings {
    code_digits: NonZeroU8::new(4),
    copy_form: CopyForm::Plain,
};

fn split(entry: &str) -> (&str, &str, RoadNumber) {
    let (road, number) = entry.split_once(' ').unwrap_or_default();
    (road, number, RoadNumber::read(number, SETTINGS))
}

fn entry<'a>((road, number, parts): &'a (&str, &str, RoadNumber)) -> LocomotiveEntry<'a> {
    LocomotiveEntry {
        road,
        number,
        parts,
    }
}

// Gives the linked entries as text, in alphabetical order.
fn links<'a>(engines: &[&'a str], roster: &[&'a str]) -> Vec<(&'a str, &'a str)> {
    let split_engines: Vec<_> = engines.iter().copied().map(split).collect();
    let split_roster: Vec<_> = roster.iter().copied().map(split).collect();
    let engine_entries: Vec<_> = split_engines.iter().map(entry).collect();
    let roster_entries: Vec<_> = split_roster.iter().map(entry).collect();

    let mut linked: Vec<_> = link_engines_to_roster(&engine_entries, &roster_entries)
        .into_iter()
        .filter_map(|link| Some((*engines.get(link.engine)?, *roster.get(link.roster_entry)?)))
        .collect();
    linked.sort_unstable();
    linked
}

#[test]
fn the_same_road_and_full_number_link() {
    let numbers = ["ATSF 2650", "ATSF 2651-0042", "ATSF 2652-1", "SP 2650"];
    let reversed = ["SP 2650", "ATSF 2652-1", "ATSF 2651-0042", "ATSF 2650"];

    let expected = numbers.map(|number| (number, number));
    assert_eq!(links(&numbers, &reversed), expected);
}

#[test]
fn a_plain_number_links_to_the_same_number_with_a_code_or_copy_number() {
    let plain = "ATSF 2650";

    for marked in ["ATSF 2650-0042", "ATSF 2650-0042-1", "ATSF 2650-1"] {
        assert_eq!(links(&["SP 1", marked], &[plain]), [(marked, plain)]);
        assert_eq!(links(&[plain], &["SP 1", marked]), [(plain, marked)]);
    }
}

#[test]
fn a_full_match_wins_over_a_base_match() {
    let coded = "ATSF 2650-0042";

    assert_eq!(links(&[coded], &["ATSF 2650", coded]), [(coded, coded)]);
    assert_eq!(links(&["ATSF 2650", coded], &[coded]), [(coded, coded)]);
}

#[test]
fn a_full_match_leaves_the_remaining_two_to_link_by_base_number() {
    let plain = "ATSF 2650";
    let coded = "ATSF 2650-0042";
    let other = "ATSF 2650-0043";

    let expected = [(plain, other), (coded, coded)];
    assert_eq!(links(&[plain, coded], &[coded, other]), expected);
    let expected = [(coded, coded), (other, plain)];
    assert_eq!(links(&[coded, other], &[plain, coded]), expected);
}

#[test]
fn entries_that_do_not_fit_stay_unpaired() {
    let cases = [
        ("ATSF 2650-0042", "ATSF 2650-0043"),
        ("ATSF 2650-0042", "ATSF 2650-1"),
        ("ATSF 2650", "SP 2650"),
        ("ATSF 2650", "SP 2650-0042"),
        ("ATSF 2650", "atsf 2650"),
        ("ATSF 2650", "ATSF 02650"),
        (" 2650", " 2650"),
        (" 2650", " 2650-0042"),
        ("ATSF ", "ATSF "),
        ("ATSF -0042", "ATSF -0042"),
        ("ATSF ", "ATSF -0042"),
    ];

    for (engine, roster_entry) in cases {
        assert_eq!(links(&[engine], &[roster_entry]), []);
    }
}

#[test]
fn a_repeat_on_either_side_blocks_the_link() {
    let cases = [
        (["ATSF 2650", "ATSF 2650"], "ATSF 2650"),
        (["ATSF 2650-0042", "ATSF 2650-0042"], "ATSF 2650-0042"),
        (["ATSF 2650-0042", "ATSF 2650-0043"], "ATSF 2650"),
        (["ATSF 2650", "ATSF 2650"], "ATSF 2650-0042"),
    ];

    for (repeats, single) in cases {
        assert_eq!(links(&repeats, &[single]), []);
        assert_eq!(links(&[single], &repeats), []);
    }
}

#[test]
fn an_entry_with_a_repeated_full_match_does_not_link_by_base_number() {
    let coded = "ATSF 2650-0042";
    let repeats = [coded, coded, "ATSF 2650"];

    assert_eq!(links(&[coded], &repeats), []);
    assert_eq!(links(&repeats, &[coded]), []);
}

#[test]
fn an_entry_that_does_not_fit_does_not_block_a_link() {
    let plain_and_coded = ["ATSF 2650", "ATSF 2650-0042"];
    let other = "ATSF 2650-0043";

    assert_eq!(links(&plain_and_coded, &[other]), [("ATSF 2650", other)]);
    assert_eq!(links(&[other], &plain_and_coded), [(other, "ATSF 2650")]);
}

#[test]
fn the_order_of_the_lists_does_not_matter() {
    let mut engines = ["N 1", "N 2", "N 2-0042", "N 3-0001", "N 4", "N 4"];
    let mut roster = ["N 1-1", "N 2-0042", "N 2-0043", "N 3", "N 3-0002", "N 4"];
    let expected = links(&engines, &roster);
    assert_eq!(expected.len(), 4);

    engines.reverse();
    assert_eq!(links(&engines, &roster), expected);
    roster.reverse();
    assert_eq!(links(&engines, &roster), expected);
}
