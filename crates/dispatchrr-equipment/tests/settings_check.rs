//! These tests compare made-up settings with made-up places.

mod common;

use std::collections::BTreeMap;

use common::place;
use dispatchrr_equipment::{
    CopyForm, LabelCodes, LayoutSettings, NamedPlace, Place, PlaceLookup, PlaceSettings, Role,
    SettingsMistake,
};

fn check(places: &[Place], roles: &[(&str, Option<Role>)]) -> Vec<SettingsMistake> {
    let roles = roles.iter().map(|&(key, role)| {
        let settings = PlaceSettings {
            role,
            label_codes: None,
        };
        (key.to_owned(), settings)
    });
    let settings = LayoutSettings {
        label_codes: LabelCodes::Unused,
        copy_form: CopyForm::Plain,
        places: roles.collect::<BTreeMap<_, _>>(),
    };
    settings.check_places(&PlaceLookup::new(places))
}

fn named(key: &str) -> NamedPlace {
    NamedPlace {
        key: key.to_owned(),
        name: format!("The {key}"),
    }
}

fn missing(key: &str) -> SettingsMistake {
    SettingsMistake::MissingPlace {
        key: key.to_owned(),
    }
}

fn house() -> [Place; 4] {
    [
        place("house", None),
        place("basement", Some("house")),
        place("shelf", Some("basement")),
        place("box", Some("shelf")),
    ]
}

#[test]
fn a_place_that_the_layout_does_not_have_is_a_mistake() {
    let found = check(&house(), &[("box", None), ("attic", Some(Role::Storage))]);
    assert_eq!(found, [missing("attic")]);
}

#[test]
fn a_fault_or_a_stage_that_contains_places_is_a_mistake() {
    let found = check(
        &house(),
        &[
            ("shelf", Some(Role::Fault)),
            ("basement", Some(Role::Stage)),
        ],
    );
    assert_eq!(
        found,
        [
            SettingsMistake::StageHasPlaces(named("basement")),
            SettingsMistake::FaultHasPlaces(named("shelf")),
        ]
    );
}

#[test]
fn places_with_allowed_roles_have_no_mistakes() {
    let found = check(
        &house(),
        &[
            ("box", Some(Role::Fault)),
            ("house", Some(Role::Shop)),
            ("basement", Some(Role::Storage)),
            ("shelf", Some(Role::Layout)),
        ],
    );
    assert_eq!(found, []);

    let found = check(
        &[place("tray", Some("bench"))],
        &[("tray", Some(Role::Stage))],
    );
    assert_eq!(found, []);
}

#[test]
fn missing_places_are_listed_first() {
    let found = check(
        &house(),
        &[
            ("basement", Some(Role::Fault)),
            ("zoo", None),
            ("attic", None),
        ],
    );
    assert_eq!(
        found,
        [
            missing("attic"),
            missing("zoo"),
            SettingsMistake::FaultHasPlaces(named("basement")),
        ]
    );
}

#[test]
fn a_fault_or_a_stage_at_the_top_of_a_deep_tree_is_a_mistake() {
    let found = check(&house(), &[("house", Some(Role::Stage))]);
    assert_eq!(found, [SettingsMistake::StageHasPlaces(named("house"))]);
}

#[test]
fn the_text_of_a_mistake_names_the_place() {
    let mistakes = [
        missing("attic"),
        SettingsMistake::FaultHasPlaces(named("shelf")),
        SettingsMistake::StageHasPlaces(named("basement")),
    ];
    assert_eq!(
        mistakes.map(|mistake| mistake.to_string()),
        [
            "the layout has no place with the ID attic",
            "shelf (The shelf) cannot have the role \"fault\" because it contains other places",
            "basement (The basement) cannot have the role \"stage\" because it contains other places",
        ]
    );
}

#[test]
fn an_empty_layout_has_none_of_the_places_in_the_settings() {
    assert_eq!(check(&[], &[]), []);
    assert_eq!(check(&[], &[("box", Some(Role::Fault))]), [missing("box")]);
}
