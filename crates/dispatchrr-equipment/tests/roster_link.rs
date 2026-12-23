//! These tests link and count short lists of engines and roster entries. Each
//! entry is written as a road name, a space, and a road number.

use std::num::NonZeroU8;

use dispatchrr_equipment::{
    CopyForm, LocomotiveEntry, RoadNumber, RoadNumberSettings, count_locomotives,
    link_engines_to_roster,
};

const SETTINGS: RoadNumberSettings = RoadNumberSettings {
    code_digits: NonZeroU8::new(4),
    copy_form: CopyForm::Plain,
};

const NO_CODES: RoadNumberSettings = RoadNumberSettings {
    code_digits: None,
    copy_form: CopyForm::Plain,
};

// A road name, a road number, and the parts of the road number.
type Split<'a> = (&'a str, &'a str, RoadNumber);

fn split(entry: &str) -> Split<'_> {
    split_with(SETTINGS, entry)
}

fn split_with(settings: RoadNumberSettings, entry: &str) -> Split<'_> {
    let (road, number) = entry.split_once(' ').unwrap_or_default();
    (road, number, RoadNumber::read(number, settings))
}

fn entry<'a>((road, number, parts): &'a Split<'_>) -> LocomotiveEntry<'a> {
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

fn count(engines: &[&str], roster: &[&str]) -> usize {
    let engines: Vec<_> = engines.iter().copied().map(split).collect();
    let roster: Vec<_> = roster.iter().copied().map(split).collect();
    count_split(&engines, &roster)
}

// Counts the locomotives, then counts them again with the roster reversed and
// with the two lists swapped. The number must stay the same.
fn count_split(engines: &[Split<'_>], roster: &[Split<'_>]) -> usize {
    let engine_entries: Vec<_> = engines.iter().map(entry).collect();
    let mut roster_entries: Vec<_> = roster.iter().map(entry).collect();
    let counted = count_locomotives(&engine_entries, &roster_entries);

    roster_entries.reverse();
    assert_eq!(count_locomotives(&engine_entries, &roster_entries), counted);
    assert_eq!(count_locomotives(&roster_entries, &engine_entries), counted);
    counted
}

#[test]
fn the_same_road_and_full_number_link() {
    let numbers = ["ATSF 2650", "ATSF 2651-0042", "ATSF 2652-1", "SP 2650"];
    let reversed = ["SP 2650", "ATSF 2652-1", "ATSF 2651-0042", "ATSF 2650"];

    let expected = numbers.map(|number| (number, number));
    assert_eq!(links(&numbers, &reversed), expected);
}

#[test]
fn a_number_links_to_the_same_number_with_a_code_or_copy_number() {
    let base = "ATSF 2650";

    for longer in ["ATSF 2650-0042", "ATSF 2650-0042-1", "ATSF 2650-1"] {
        assert_eq!(links(&["SP 1", longer], &[base]), [(longer, base)]);
        assert_eq!(links(&[base], &["SP 1", longer]), [(base, longer)]);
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
    let base = "ATSF 2650";
    let coded = "ATSF 2650-0042";
    let other = "ATSF 2650-0043";

    let expected = [(base, other), (coded, coded)];
    assert_eq!(links(&[base, coded], &[coded, other]), expected);
    let expected = [(coded, coded), (other, base)];
    assert_eq!(links(&[coded, other], &[base, coded]), expected);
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
    let base_and_coded = ["ATSF 2650", "ATSF 2650-0042"];
    let other = "ATSF 2650-0043";

    assert_eq!(links(&base_and_coded, &[other]), [("ATSF 2650", other)]);
    assert_eq!(links(&[other], &base_and_coded), [(other, "ATSF 2650")]);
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

#[test]
fn empty_lists_count_as_no_locomotives() {
    assert_eq!(count(&[], &[]), 0);
}

#[test]
fn a_linked_pair_counts_once() {
    assert_eq!(
        count(&["ATSF 2650", "SP 1"], &["ATSF 2650-0042", "SP 1"]),
        2
    );
}

#[test]
fn only_the_entries_left_after_linking_are_paired_for_the_count() {
    let engines = ["ATSF 2650", " 2650-0042"];
    let roster = ["ATSF 2650-0042", " 2650-0043"];

    assert_eq!(count(&engines, &roster), 3);
}

#[test]
fn the_same_full_number_fits_when_the_lists_are_split_by_different_settings() {
    let engines = [split("ATSF 2650-0042")];

    for number in ["ATSF 2650-0042", " 2650-0042"] {
        let roster_entry = split_with(NO_CODES, number);
        assert_eq!(count_split(&engines, &[roster_entry]), 1);
    }
}

#[test]
fn the_same_number_split_two_ways_in_one_list_is_compared_both_ways() {
    let number = "ATSF 2650-0042";
    let engines = [split(number), split_with(NO_CODES, number)];
    let roster = [split("ATSF 2650"), split("ATSF 2650")];

    assert_eq!(count_split(&engines, &roster), 3);
}

#[test]
fn repeats_count_as_the_fewest_locomotives_they_can_stand_for() {
    let repeats = ["ATSF 2650", "ATSF 2650"];

    assert_eq!(count(&["ATSF 2650"], &repeats), 2);
    assert_eq!(count(&repeats, &repeats), 2);
    assert_eq!(count(&["ATSF 2650", "ATSF 2650-1"], &repeats), 2);
    assert_eq!(count(&["ATSF 2650-1", "ATSF 2650-1"], &["ATSF 2650-1"]), 2);
}

#[test]
fn an_empty_road_name_fits_any_road_name() {
    for number in ["2650", "2650-0042"] {
        let named = format!("ATSF {number}");
        let unnamed = format!(" {number}");

        assert_eq!(count(&[&unnamed], &[&named]), 1);
        assert_eq!(count(&[&unnamed], &[&unnamed]), 1);
        assert_eq!(count(&[" 2650"], &[&named]), 1);
    }
}

#[test]
fn an_entry_that_fits_two_leaves_the_right_one_for_the_other() {
    let engines = [" 2650", "ATSF 2650-0042"];
    let roster = ["SP 2650", " 2650-0042"];

    assert_eq!(count(&engines, &roster), 2);
}

#[test]
fn entries_that_do_not_fit_count_one_each() {
    let cases = [
        ("ATSF 2650-0042", "ATSF 2650-0043"),
        (" 2650-0042", "ATSF 2650-0043"),
        ("ATSF 2650", "SP 2650"),
        ("ATSF 2650", "ATSF 2651"),
        (" 2650", " 2651"),
        ("ATSF ", "ATSF "),
        ("ATSF -0042", "ATSF -0042"),
    ];

    for (engine, roster_entry) in cases {
        assert_eq!(count(&[engine], &[roster_entry]), 2);
    }
}
