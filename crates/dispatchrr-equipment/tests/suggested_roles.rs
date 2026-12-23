//! These tests check the roles suggested for places. The roles are in
//! `docs/architecture/0005-inventory.md`, section 1.

use std::collections::BTreeMap;
use std::error::Error;

use dispatchrr_core::{TextFile, TextLookup};
use dispatchrr_equipment::{
    MatchingWords, Place, PlaceLookup, Role, TEXT_FILES, TrackType, suggest_roles,
};

const LAYOUT: Option<Role> = Some(Role::Layout);
const STORAGE: Option<Role> = Some(Role::Storage);
const SHOP: Option<Role> = Some(Role::Shop);
const FAULT: Option<Role> = Some(Role::Fault);
const STAGE: Option<Role> = Some(Role::Stage);

const SPUR: Option<TrackType> = Some(TrackType::Spur);
const YARD: Option<TrackType> = Some(TrackType::Yard);
const INTERCHANGE: Option<TrackType> = Some(TrackType::Interchange);
const STAGING: Option<TrackType> = Some(TrackType::Staging);
const UNKNOWN: Option<TrackType> = None;

const GERMAN: TextFile = TextFile {
    language: "de",
    path: "de/matching-words.ftl",
    text: "
equipment-storage-words =
    regal
    kiste
equipment-shop-words = werkstatt
equipment-fault-words = defekt
equipment-stage-words = lackieren
equipment-neutral-words = keller
",
};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
type Track<'a> = (&'a str, Option<TrackType>);
type Roles = BTreeMap<String, Option<Role>>;

fn place(key: &str, name: &str, inside: Option<&str>, track_type: Option<TrackType>) -> Place {
    Place {
        key: key.to_owned(),
        name: name.to_owned(),
        inside: inside.map(str::to_owned),
        track_type,
    }
}

// The key of the location is `location`. The key of each track is its name.
fn suggest_in(language: &str, name: &str, tracks: &[Track<'_>]) -> TestResult<Roles> {
    let tracks = tracks.iter();
    let mut places: Vec<_> = tracks
        .map(|&(name, track_type)| place(name, name, Some("location"), track_type))
        .collect();
    places.push(place("location", name, None, None));
    suggest_for(language, &places)
}

fn suggest_for(language: &str, places: &[Place]) -> TestResult<Roles> {
    let texts = TextLookup::new(&[TEXT_FILES, &[GERMAN]].concat())?;
    let words = MatchingWords::read(&texts, &language.parse()?)?;
    Ok(suggest_roles(&PlaceLookup::new(places), &words))
}

fn location_role(name: &str, tracks: &[Track<'_>]) -> TestResult<Option<Role>> {
    let suggested = suggest_in("en-US", name, tracks)?;
    Ok(suggested.get("location").copied().flatten())
}

fn track_role(location: &str, track: Track<'_>) -> TestResult<Option<Role>> {
    let suggested = suggest_in("en-US", location, &[track])?;
    Ok(suggested.get(track.0).copied().flatten())
}

#[test]
fn a_name_with_only_known_words_suggests_shop_or_storage() -> TestResult {
    let role = |name| location_role(name, &[("Track 1", YARD)]);

    for name in ["Shop", "REPAIR", "RIP track", "Bad-order", "My shop"] {
        assert_eq!(role(name)?, SHOP, "{name}");
    }

    for name in ["Workbench", "Workshop"] {
        assert_eq!(role(name)?, SHOP, "{name}");
    }

    for name in ["Storage", "Shelf 2", "Box A1", "Drawer B", "The cabinet"] {
        assert_eq!(role(name)?, STORAGE, "{name}");
    }

    for name in ["Go-Bag", "Tub 1", "Carry case", "Shelf B", "Shelf 2-3"] {
        assert_eq!(role(name)?, STORAGE, "{name}");
    }

    Ok(())
}

#[test]
fn a_shop_or_storage_name_with_another_word_gets_no_suggestion() -> TestResult {
    for name in ["Blue tote", "Display case", "Acme Storage", "B&M Storage"] {
        assert_eq!(location_role(name, &[("Track 1", YARD)])?, None, "{name}");
    }

    for name in ["Sam's shop", "Workshop Supply", "C&O Shops"] {
        assert_eq!(location_role(name, &[("Track 1", YARD)])?, None, "{name}");
    }

    assert_eq!(location_role("Boxford", &[("Track 1", YARD)])?, LAYOUT);
    assert_eq!(location_role("Boxford", &[("Dock", SPUR)])?, None);
    Ok(())
}

#[test]
fn a_shop_name_with_signs_of_storage_gets_no_suggestion() -> TestResult {
    let shelves = [("Shelf 1", YARD), ("Shelf 2", YARD)];
    assert_eq!(location_role("Workshop", &shelves)?, None);
    assert_eq!(location_role("Sam's shop", &shelves)?, None);
    assert_eq!(location_role("Shop storage", &shelves)?, None);

    for track_type in [SPUR, INTERCHANGE, STAGING, UNKNOWN] {
        let shelves = [("Shelf 1", track_type), ("Shelf 2", track_type)];
        assert_eq!(location_role("Workshop", &shelves)?, None);
    }

    let one_shelf = [("Shelf 1", YARD), ("Track 1", YARD)];
    assert_eq!(location_role("Workshop", &one_shelf)?, SHOP);
    assert_eq!(location_role("Shop storage", &one_shelf)?, None);
    assert_eq!(location_role("Cabinet Shop", &one_shelf)?, None);
    Ok(())
}

#[test]
fn a_location_is_storage_if_every_track_is_named_for_storage() -> TestResult {
    let role = |name, second| location_role(name, &[("Box A1", YARD), second]);

    for name in ["Hallway", "Blue tote"] {
        assert_eq!(role(name, ("Box A2", YARD))?, STORAGE, "{name}");
        assert_eq!(role(name, ("Box A2", UNKNOWN))?, STORAGE, "{name}");
        assert_eq!(role(name, ("Box A2", STAGING))?, None, "{name}");
        assert_eq!(role(name, ("Box A2", SPUR))?, None, "{name}");
        assert_eq!(role(name, ("Track 2", YARD))?, None, "{name}");
    }

    Ok(())
}

#[test]
fn a_track_that_trains_use_suggests_the_layout() -> TestResult {
    let role = |tracks: &[Track<'_>]| location_role("Pine Hollow", tracks);

    for track_type in [YARD, INTERCHANGE, STAGING] {
        assert_eq!(role(&[("Mill", SPUR), ("Track 2", track_type)])?, LAYOUT);
    }

    assert_eq!(role(&[("Yard 1", YARD), ("Grain bins", SPUR)])?, LAYOUT);
    assert_eq!(role(&[("Engine stalls", YARD)])?, LAYOUT);
    assert_eq!(role(&[("Box Elder", STAGING)])?, LAYOUT);
    assert_eq!(role(&[("Box Elder", INTERCHANGE)])?, LAYOUT);
    assert_eq!(role(&[("Mill", SPUR)])?, None);
    assert_eq!(role(&[("Track 1", UNKNOWN)])?, None);
    assert_eq!(role(&[])?, None);
    Ok(())
}

#[test]
fn a_fault_or_stage_track_keeps_a_location_from_being_the_layout() -> TestResult {
    let role = |track| location_role("Hallway", &[("Track 1", YARD), track]);

    for name in ["Broken coupler", "Bad couplers", "Bad wheel", "Bad wheels"] {
        assert_eq!(role((name, YARD))?, None, "{name}");
    }

    for name in ["Intake", "Needs programming", "Needs paint", "Paint track"] {
        assert_eq!(role((name, YARD))?, None, "{name}");
    }

    for name in ["Stalling", "Too light"] {
        assert_eq!(role((name, UNKNOWN))?, None, "{name}");
    }

    for track_type in [SPUR, INTERCHANGE, STAGING] {
        assert_eq!(role(("Broken Bow", track_type))?, LAYOUT);
    }

    Ok(())
}

#[test]
fn a_shop_or_storage_name_with_a_track_for_trains_gets_no_suggestion() -> TestResult {
    for track_type in [INTERCHANGE, STAGING] {
        for name in ["Storage tracks", "Shelf 2", "RIP track", "Shop"] {
            let tracks = [("Track 1", YARD), ("Track 2", track_type)];
            assert_eq!(location_role(name, &tracks)?, None, "{name}");
        }
    }

    Ok(())
}

#[test]
fn a_location_with_only_shop_tracks_is_not_the_layout() -> TestResult {
    let role = |second| location_role("Hallway", &[("Repair", YARD), second]);

    assert_eq!(role(("Workbench", YARD))?, None);
    assert_eq!(role(("Workbench", UNKNOWN))?, None);
    assert_eq!(role(("Mill", SPUR))?, None);

    for track_type in [YARD, UNKNOWN, INTERCHANGE, STAGING] {
        assert_eq!(role(("Track 1", track_type))?, LAYOUT);
    }

    Ok(())
}

#[test]
fn a_location_named_only_for_a_room_is_not_the_layout() -> TestResult {
    for name in ["Basement", "Closet", "Garage"] {
        let role = |first, second| location_role(name, &[(first, YARD), second]);

        assert_eq!(role("Athearn", ("Kato", YARD))?, None, "{name}");
        assert_eq!(role("Shelf 1", ("Shelf 2", YARD))?, STORAGE, "{name}");
        assert_eq!(role("Track 1", ("Track 2", STAGING))?, LAYOUT, "{name}");
        assert_eq!(role("Track 1", ("Track 2", INTERCHANGE))?, LAYOUT, "{name}");
    }

    Ok(())
}

#[test]
fn an_industry_with_storage_or_shop_spurs_gets_no_suggestion() -> TestResult {
    let tracks = [("Storage A", SPUR), ("Shop", SPUR), ("Broken Glass", SPUR)];
    assert_eq!(location_role("Frysinger Engine Works", &tracks)?, None);
    Ok(())
}

#[test]
fn the_words_are_in_the_layouts_language() -> TestResult {
    let role = |name| -> TestResult<Option<Role>> {
        let suggested = suggest_in("de", name, &[("Gleis 1", YARD)])?;
        Ok(suggested.get("location").copied().flatten())
    };

    assert_eq!(role("Regal 2")?, STORAGE);
    assert_eq!(role("Shelf 2")?, LAYOUT);

    let suggested = suggest_in("de", "Bahnhof", &[("Kupplung defekt", YARD)])?;
    assert_eq!(suggested.get("Kupplung defekt").copied().flatten(), FAULT);
    assert!(suggest_in("pl", "Regal 2", &[]).is_err());
    Ok(())
}

#[test]
fn shop_tracks_are_suggested_as_faults_and_stages() -> TestResult {
    let role = |name| track_role("Shop", (name, SPUR));

    for name in ["Intake", "Needs programming", "Needs test", "Paint shop"] {
        assert_eq!(role(name)?, STAGE, "{name}");
    }

    for name in ["Broken coupler", "Bad couplers", "Bad wheel", "Bad wheels"] {
        assert_eq!(role(name)?, FAULT, "{name}");
    }

    for name in ["Stalling", "Too light", "Loose coupler"] {
        assert_eq!(role(name)?, FAULT, "{name}");
    }

    assert_eq!(role("Track 7")?, None);
    assert_eq!(role("Paint broken steps")?, None);
    Ok(())
}

#[test]
fn a_shelf_in_a_shop_is_storage() -> TestResult {
    let tracks = [
        ("Track 1", YARD),
        ("Shelf 1", YARD),
        ("Shelf 2", SPUR),
        ("Loose parts drawer", YARD),
        ("Broken shelf", YARD),
        ("Paint shelf", YARD),
        ("Paint broken shelf", YARD),
    ];
    let suggested = suggest_in("en-US", "Workshop", &tracks)?;
    let role = |track| suggested.get(track).copied().flatten();

    assert_eq!(role("location"), SHOP);
    assert_eq!(role("Shelf 1"), STORAGE);
    assert_eq!(role("Shelf 2"), STORAGE);
    assert_eq!(role("Loose parts drawer"), STORAGE);
    assert_eq!(role("Broken shelf"), FAULT);
    assert_eq!(role("Paint shelf"), STAGE);
    assert_eq!(role("Paint broken shelf"), None);
    Ok(())
}

#[test]
fn a_track_outside_a_shop_can_be_a_shop_or_a_fault() -> TestResult {
    for location in ["Storage", "Pine Hollow", "Sam's shop"] {
        for track_type in [YARD, UNKNOWN] {
            let role = |name| track_role(location, (name, track_type));

            assert_eq!(role("RIP track")?, SHOP, "{location}");
            assert_eq!(role("Broken coupler")?, FAULT, "{location}");
            assert_eq!(role("Repair broken steps")?, None, "{location}");
            assert_eq!(role("Test track")?, None, "{location}");
            assert_eq!(role("Engine stalls")?, None, "{location}");
            assert_eq!(role("Loose cars")?, None, "{location}");
            assert_eq!(role("Shelf 2")?, None, "{location}");
        }
    }

    Ok(())
}

#[test]
fn a_track_named_for_a_town_or_an_industry_gets_no_suggestion() -> TestResult {
    for track_type in [SPUR, INTERCHANGE, STAGING] {
        for name in ["Broken Bow", "Shop", "Storage A"] {
            let role = track_role("Pine Hollow", (name, track_type))?;
            assert_eq!(role, None, "{name}");
        }
    }

    Ok(())
}

// Each entry has the name of a place, the name of the place around it, and the
// track type. The key of a place is its name.
fn suggest_map(tree: &[(&str, &str, Option<TrackType>)]) -> TestResult<Roles> {
    let places = tree
        .iter()
        .map(|&(name, inside, track_type)| place(name, name, Some(inside), track_type));
    suggest_for("en-US", &places.collect::<Vec<_>>())
}

fn suggest_tree(tree: &[(&str, &str, Option<TrackType>)]) -> TestResult<Vec<Option<Role>>> {
    let suggested = suggest_map(tree)?;
    let role = |name| suggested.get(name).copied().flatten();
    Ok(tree.iter().map(|&(name, ..)| role(name)).collect())
}

#[test]
fn a_person_is_asked_about_a_track_with_no_location_around_it() -> TestResult {
    let names = [
        "Storage A",
        "Shop",
        "Main yard",
        "Broken coupler",
        "Broken shelf",
    ];

    for name in names {
        for track_type in [SPUR, YARD, INTERCHANGE, STAGING] {
            let suggested = suggest_map(&[(name, "", track_type)])?;
            assert_eq!(suggested, [(name.to_owned(), None)].into(), "{name}");
        }
    }

    assert_eq!(suggest_tree(&[("Shelf 1", "", UNKNOWN)])?, [STORAGE]);
    Ok(())
}

#[test]
fn a_location_is_judged_by_the_tracks_directly_inside_it() -> TestResult {
    let tree = [
        ("House", "", UNKNOWN),
        ("Closet", "House", UNKNOWN),
        ("Red tote", "Closet", UNKNOWN),
        ("Pine Hollow", "House", UNKNOWN),
        ("Main yard", "Pine Hollow", YARD),
        ("Hallway", "House", UNKNOWN),
        ("Athearn", "Hallway", UNKNOWN),
    ];
    let expected = [None, STORAGE, None, LAYOUT, None, None, None];
    assert_eq!(suggest_tree(&tree)?, expected);
    Ok(())
}

#[test]
fn a_track_can_be_several_levels_inside_a_shop() -> TestResult {
    let tree = [
        ("Workshop", "", UNKNOWN),
        ("Bench", "Workshop", UNKNOWN),
        ("Needs paint", "Bench", UNKNOWN),
        ("Cabinet", "Workshop", UNKNOWN),
        ("Intake", "Cabinet", UNKNOWN),
    ];
    assert_eq!(suggest_tree(&tree)?, [SHOP, None, STAGE, STORAGE, None]);
    Ok(())
}

#[test]
fn a_track_that_contains_places_is_not_a_fault() -> TestResult {
    let tree = [
        ("Hallway", "", UNKNOWN),
        ("Broken coupler", "Hallway", YARD),
        ("RIP track", "Hallway", YARD),
        ("Red tote", "Broken coupler", UNKNOWN),
        ("Blue tote", "RIP track", UNKNOWN),
        ("Bad wheel", "", YARD),
        ("Tray", "Bad wheel", UNKNOWN),
    ];
    let expected = [None, None, SHOP, None, None, None, None];
    assert_eq!(suggest_tree(&tree)?, expected);
    Ok(())
}

#[test]
fn places_inside_each_other_still_get_suggestions() -> TestResult {
    let tree = [("Shelf 1", "Box 1", UNKNOWN), ("Box 1", "Shelf 1", UNKNOWN)];
    assert_eq!(suggest_tree(&tree)?, [STORAGE, STORAGE]);
    Ok(())
}

#[test]
fn a_person_is_asked_about_a_town_in_a_storage_room() -> TestResult {
    let suggested = suggest_map(&[
        ("Basement", "", UNKNOWN),
        ("Shelf 1", "Basement", UNKNOWN),
        ("Pine Hollow", "Basement", UNKNOWN),
        ("Mill", "Pine Hollow", SPUR),
    ])?;
    let expected = [("Basement", STORAGE), ("Pine Hollow", None)];
    assert_eq!(
        suggested,
        expected.map(|(key, role)| (key.to_owned(), role)).into()
    );
    Ok(())
}

#[test]
fn the_tracks_of_a_town_in_a_shop_are_not_shop_tracks() -> TestResult {
    for track_type in [SPUR, YARD, INTERCHANGE, STAGING] {
        let tree = [
            ("Workshop", "", UNKNOWN),
            ("Pine Hollow", "Workshop", UNKNOWN),
            ("Mill", "Pine Hollow", SPUR),
            ("Needs paint", "Pine Hollow", track_type),
            ("Side room", "Pine Hollow", UNKNOWN),
            ("Intake", "Side room", UNKNOWN),
        ];
        assert_eq!(suggest_tree(&tree)?[3], None);
        assert_eq!(suggest_tree(&tree)?[5], None);
    }

    let tree = [
        ("Workshop", "", UNKNOWN),
        ("Pine Hollow", "Workshop", UNKNOWN),
        ("Broken Bow", "Pine Hollow", SPUR),
    ];
    assert_eq!(suggest_tree(&tree)?, [SHOP, None, None]);
    Ok(())
}

#[test]
fn a_shop_track_that_contains_places_is_not_a_stage() -> TestResult {
    let tree = [
        ("Workshop", "", UNKNOWN),
        ("Intake", "Workshop", YARD),
        ("Tray", "Intake", UNKNOWN),
    ];
    assert_eq!(suggest_tree(&tree)?, [SHOP, None, None]);
    Ok(())
}
