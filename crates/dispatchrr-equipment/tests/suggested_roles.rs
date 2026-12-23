//! These tests check the roles suggested for one location. The roles are in
//! `docs/architecture/0005-inventory.md`, section 1.

use std::collections::BTreeMap;
use std::error::Error;

use dispatchrr_core::TextLookup;
use dispatchrr_equipment::{
    LocationEntry, MatchingWords, Role, TEXT_FILES, TrackEntry, TrackType, suggest_roles,
};

const LAYOUT: Option<Role> = Some(Role::Layout);
const STORAGE: Option<Role> = Some(Role::Storage);
const SHOP: Option<Role> = Some(Role::Shop);

const SPUR: Option<TrackType> = Some(TrackType::Spur);
const YARD: Option<TrackType> = Some(TrackType::Yard);
const INTERCHANGE: Option<TrackType> = Some(TrackType::Interchange);
const STAGING: Option<TrackType> = Some(TrackType::Staging);
const UNKNOWN: Option<TrackType> = None;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
type Track<'a> = (&'a str, Option<TrackType>);

// The location has the ID `location`. The ID of each track is its name.
fn suggest(name: &str, tracks: &[Track<'_>]) -> TestResult<BTreeMap<String, Role>> {
    let texts = TextLookup::new(TEXT_FILES)?;
    let words = MatchingWords::read(&texts, &"en-US".parse()?)?;
    let tracks = tracks.iter().map(|&(name, track_type)| TrackEntry {
        id: name,
        name,
        track_type,
    });
    let location = LocationEntry {
        id: "location",
        name,
        tracks: tracks.collect(),
    };
    Ok(suggest_roles(&[location], &words))
}

fn location_role(name: &str, tracks: &[Track<'_>]) -> TestResult<Option<Role>> {
    Ok(suggest(name, tracks)?.get("location").copied())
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
