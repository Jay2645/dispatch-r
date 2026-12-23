//! These tests check the roles suggested for one location and its tracks. The
//! roles are in `docs/architecture/0005-inventory.md`, section 1.

use dispatchrr_equipment::TrackType::{Interchange, Spur, Staging, Yard};
use dispatchrr_equipment::{LocationEntry, Role, TrackEntry, TrackType, suggest_roles};

const LAYOUT: Option<Role> = Some(Role::Layout);
const STORAGE: Option<Role> = Some(Role::Storage);
const SHOP: Option<Role> = Some(Role::Shop);
const FAULT: Option<Role> = Some(Role::Fault);
const STAGE: Option<Role> = Some(Role::Stage);

// Returns the role of the location and the role of each track, in that order.
fn suggest(name: &str, tracks: &[(&str, TrackType)]) -> Vec<Option<Role>> {
    let ids = ["7s1", "7s2", "7s3"];
    let mut location = LocationEntry {
        id: "7",
        name,
        tracks: Vec::new(),
    };

    for (id, (name, track_type)) in ids.iter().zip(tracks) {
        location.tracks.push(TrackEntry {
            id,
            name,
            track_type: Some(*track_type),
        });
    }

    let suggested = suggest_roles(&[location]);
    let track_roles = ids
        .iter()
        .take(tracks.len())
        .map(|id| suggested.tracks.get(*id).copied());
    [suggested.locations.get("7").copied()]
        .into_iter()
        .chain(track_roles)
        .collect()
}

#[test]
fn a_name_with_only_known_words_suggests_shop_or_storage() {
    let suggest = |name| suggest(name, &[("Track 1", Yard)]);

    for name in ["Shop", "REPAIR", "RIP track", "Bad-order", "My shop"] {
        assert_eq!(suggest(name), [SHOP, None], "{name}");
    }

    for name in ["Workbench", "Workshop"] {
        assert_eq!(suggest(name), [SHOP, None], "{name}");
    }

    for name in ["Storage", "Shelf 2", "Box A1", "Drawer B", "The cabinet"] {
        assert_eq!(suggest(name), [STORAGE, None], "{name}");
    }

    for name in ["Go-Bag", "Tub 1", "Carry case"] {
        assert_eq!(suggest(name), [STORAGE, None], "{name}");
    }
}

#[test]
fn a_name_with_any_other_word_does_not_suggest_shop_or_storage() {
    for name in ["Boxford", "Workshop Supply", "Acme Storage", "Cabinet Shop"] {
        assert_eq!(suggest(name, &[("Dock", Spur)]), [None, None], "{name}");
        assert_eq!(
            suggest(name, &[("Track 1", Yard)]),
            [LAYOUT, None],
            "{name}"
        );
    }
}

#[test]
fn a_location_is_storage_if_every_track_is_named_for_storage() {
    let hallway = |second| suggest("Hallway", &[("Box A1", Yard), second]);

    assert_eq!(hallway(("Box A2", Staging)), [STORAGE, None, None]);
    assert_eq!(hallway(("Box A2", Spur)), [None; 3]);
    assert_eq!(hallway(("Track 2", Yard)), [None; 3]);
}

#[test]
fn a_track_that_trains_use_suggests_the_layout() {
    for track_type in [Yard, Interchange, Staging] {
        let tracks = [("Mill", Spur), ("Track 2", track_type)];
        assert_eq!(suggest("Pine Hollow", &tracks), [LAYOUT, None, None]);
    }

    let tracks = [("Yard 1", Yard), ("Grain bins", Spur)];
    assert_eq!(suggest("Pine Hollow", &tracks), [LAYOUT, None, None]);
    assert_eq!(suggest("Pine Hollow", &[("Mill", Spur)]), [None, None]);
    assert_eq!(suggest("Pine Hollow", &[]), [None]);
}

#[test]
fn storage_named_in_another_language_is_suggested_as_the_layout() {
    assert_eq!(suggest("Lager", &[("Kiste 1", Yard)]), [LAYOUT, None]);
}

#[test]
fn a_track_named_for_a_fault_keeps_a_location_from_being_the_layout() {
    let tracks = [("Broken coupler", Yard), ("Needs test", Yard)];
    assert_eq!(suggest("Sam's shop", &tracks), [None, FAULT, None]);
}

#[test]
fn an_industry_with_storage_or_shop_spurs_gets_no_suggestion() {
    let tracks = [("Storage A", Spur), ("Shop", Spur), ("Broken Glass", Spur)];
    assert_eq!(suggest("Frysinger Engine Works", &tracks), [None; 4]);
}

#[test]
fn shop_tracks_are_suggested_as_faults_and_stages() {
    let shop_track = |name| suggest("Shop", &[(name, Spur)]);

    for name in ["Intake", "Needs programming", "Needs test", "Paint shop"] {
        assert_eq!(shop_track(name), [SHOP, STAGE], "{name}");
    }

    assert_eq!(shop_track("Broken coupler"), [SHOP, FAULT]);
    assert_eq!(shop_track("Track 7"), [SHOP, None]);
    assert_eq!(shop_track("Paint broken steps"), [SHOP, None]);
}

#[test]
fn a_track_outside_a_shop_can_be_a_shop_or_a_fault() {
    let storage_track = |name| suggest("Storage", &[(name, Yard)]);

    assert_eq!(storage_track("RIP track"), [STORAGE, SHOP]);
    assert_eq!(storage_track("Broken coupler"), [STORAGE, FAULT]);
    assert_eq!(storage_track("Repair broken steps"), [STORAGE, None]);
    assert_eq!(storage_track("Test track"), [STORAGE, None]);
    assert_eq!(
        suggest("Pine Hollow", &[("RIP track", Yard)]),
        [LAYOUT, SHOP]
    );
}

#[test]
fn a_track_of_unknown_type_does_not_suggest_the_layout() {
    let track = TrackEntry {
        id: "7s1",
        name: "Track 1",
        track_type: None,
    };
    let location = LocationEntry {
        id: "7",
        name: "Pine Hollow",
        tracks: vec![track],
    };

    assert_eq!(suggest_roles(&[location]).locations.len(), 0);
}
