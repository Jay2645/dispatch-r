//! Locations and tracks, and the layout's length unit and scale.
//!
//! Expected values are the sentences of "Places" and "Settings" in
//! `docs/reference/jmri-inventory-files.md`, applied to the made-up files in `support`.

use layout_folder::{
    Error, LengthUnit, Location, Places, Scale, Settings, Track, TrackKind, Whereabouts,
};

use crate::support::{LOCATIONS, doc, locations_doc, ops, settings_doc};

fn places() -> Places {
    Places::from_documents(
        &doc(LOCATIONS),
        &settings_doc("lengthUnit=\"Feet\" scale=\"6\""),
    )
    .expect("places are read")
}

fn track<'a>(location: &'a Location, id: &str) -> &'a Track {
    location.tracks.iter().find(|t| t.id == id).expect("track")
}

#[test]
fn a_location_has_its_id_name_and_comment_with_entities_resolved_once() {
    let places = places();
    let first = places.location("1").expect("location 1");
    assert_eq!(first.name.as_deref(), Some("Shelf & Box Room"));
    // The comment keeps the HTML JMRI stored in it, and an entity written in that HTML.
    assert_eq!(
        first.comment.as_deref(),
        Some("<html><b>Top</b> shelf &amp; more</html>")
    );
    let ids: Vec<&str> = places.locations.iter().map(|l| l.id.as_str()).collect();
    assert_eq!(ids, ["1", "2"]);
}

#[test]
fn an_empty_comment_is_not_set() {
    let places = places();
    assert_eq!(places.location("2").expect("location 2").comment, None);
}

#[test]
fn a_location_lists_its_tracks_in_file_order_with_name_kind_and_length() {
    let places = places();
    let first = places.location("1").expect("location 1");
    let ids: Vec<&str> = first.tracks.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, ["1s1", "1s2", "1s3"]);

    let box_a = track(first, "1s1");
    assert_eq!(box_a.name.as_deref(), Some("Box A"));
    assert_eq!(box_a.kind, Some(TrackKind::Spur));
    assert_eq!(box_a.length, Some(100));

    let single_quoted = track(first, "1s3");
    assert_eq!(single_quoted.name.as_deref(), Some("Roundhouse '3'"));
    assert_eq!(single_quoted.kind, Some(TrackKind::Yard));
    assert_eq!(single_quoted.length, Some(5));
}

#[test]
fn the_older_loc_type_siding_is_a_spur() {
    let places = places();
    let old = track(places.location("1").expect("location 1"), "1s2");
    assert_eq!(old.kind, Some(TrackKind::Spur));
    // A large round number stays a number; what it means is for the caller.
    assert_eq!(old.length, Some(10_000));
}

#[test]
fn every_track_type_is_read_and_an_unknown_one_is_kept_as_written() {
    let document = locations_doc(
        "<location id=\"7\" name=\"L\">\
<track id=\"7s1\" trackType=\"Spur\"/><track id=\"7s2\" trackType=\"Yard\"/>\
<track id=\"7s3\" trackType=\"Interchange\"/><track id=\"7s4\" trackType=\"Staging\"/>\
<track id=\"7s5\" trackType=\"Siding\"/><track id=\"7s6\" locType=\"Yard\"/>\
<track id=\"7s7\" trackType=\"Pier\"/><track id=\"7s8\"/>\
<track id=\"7s9\" trackType=\"Yard\" locType=\"Siding\"/></location>",
    );
    let places = Places::from_documents(&document, &settings_doc("")).expect("read");
    let kinds: Vec<Option<TrackKind>> = places
        .location("7")
        .expect("location")
        .tracks
        .iter()
        .map(|t| t.kind.clone())
        .collect();
    assert_eq!(
        kinds,
        [
            Some(TrackKind::Spur),
            Some(TrackKind::Yard),
            Some(TrackKind::Interchange),
            Some(TrackKind::Staging),
            Some(TrackKind::Other("Siding".into())),
            Some(TrackKind::Yard),
            Some(TrackKind::Other("Pier".into())),
            None,
            Some(TrackKind::Yard),
        ]
    );
}

#[test]
fn a_track_without_a_length_has_none() {
    let places = places();
    let swap = track(places.location("2").expect("location 2"), "2s2");
    assert_eq!(swap.length, None);
    assert_eq!(swap.kind, Some(TrackKind::Interchange));
    assert_eq!(
        track(places.location("2").expect("location 2"), "2s1").length,
        Some(0)
    );
}

#[test]
fn the_parts_inventory_does_not_use_are_in_the_document_not_the_view() {
    let document = doc(LOCATIONS);
    let places = Places::from_documents(&document, &settings_doc("")).expect("read");
    let first = places.location("1").expect("location 1");
    assert_eq!(
        document.raw_attribute(first.element, "futureSetting"),
        Some("keep")
    );
    assert_eq!(
        document.raw_attribute(first.element, "switchList"),
        Some("true")
    );
    let moves = track(first, "1s2").element;
    assert_eq!(document.raw_attribute(moves, "moves"), Some("3"));
}

#[test]
fn a_track_id_that_is_not_one_of_the_locations_tracks_reads_as_no_track() {
    let places = places();
    let on_track = Whereabouts::Track {
        location: "1".into(),
        track: "1s1".into(),
    };
    assert_eq!(places.resolve(&on_track), on_track);

    let stale = Whereabouts::Track {
        location: "1".into(),
        track: "9s9".into(),
    };
    let belongs_elsewhere = Whereabouts::Track {
        location: "1".into(),
        track: "2s1".into(),
    };
    let at_location = Whereabouts::Location {
        location: "1".into(),
    };
    assert_eq!(places.resolve(&stale), at_location);
    assert_eq!(places.resolve(&belongs_elsewhere), at_location);
    for other in [Whereabouts::Nowhere, Whereabouts::Unknown, at_location] {
        assert_eq!(places.resolve(&other), other);
    }
}

#[test]
fn a_location_the_places_file_does_not_have_is_reported_not_placed() {
    let places = places();
    let missing = Whereabouts::MissingLocation {
        location: "77".into(),
    };
    let on_track = Whereabouts::Track {
        location: "77".into(),
        track: "77s1".into(),
    };
    let at_location = Whereabouts::Location {
        location: "77".into(),
    };
    assert_eq!(places.resolve(&on_track), missing);
    assert_eq!(places.resolve(&at_location), missing);
    // The answer is not itself a place to resolve again.
    assert_eq!(places.resolve(&missing), missing);
}

#[test]
fn the_length_unit_and_scale_come_from_the_settings() {
    let places = places();
    assert_eq!(places.settings.length_unit, Some(LengthUnit::Feet));
    assert_eq!(places.settings.scale, Some(Scale::Ho));
}

#[test]
fn the_scale_codes_are_the_numbers_the_description_lists() {
    let expected = [
        (1, Scale::Z),
        (2, Scale::N),
        (3, Scale::Tt),
        (4, Scale::HOn3),
        (5, Scale::Oo),
        (6, Scale::Ho),
        (7, Scale::Sn3),
        (8, Scale::S),
        (9, Scale::On3),
        (10, Scale::O),
        (11, Scale::Gauge1),
        (12, Scale::G),
        (13, Scale::Other(13)),
    ];
    for (code, scale) in expected {
        let settings =
            Settings::from_document(&settings_doc(&format!("scale=\"{code}\""))).expect("read");
        assert_eq!(settings.scale, Some(scale), "scale {code}");
    }
}

#[test]
fn the_length_unit_is_feet_or_meter_and_a_translated_word_is_kept() {
    let read = |attributes: &str| {
        Settings::from_document(&settings_doc(attributes))
            .expect("read")
            .length_unit
    };
    assert_eq!(read("lengthUnit=\"Feet\""), Some(LengthUnit::Feet));
    assert_eq!(read("lengthUnit=\"Meter\""), Some(LengthUnit::Meter));
    assert_eq!(
        read("lengthUnit=\"Pieds\""),
        Some(LengthUnit::Other("Pieds".into()))
    );
    assert_eq!(read("scale=\"6\""), None);
}

#[test]
fn settings_that_are_missing_are_not_set() {
    let without_element = doc(&ops("  <operations>\r\n  </operations>"));
    assert_eq!(
        Settings::from_document(&without_element).expect("read"),
        Settings::default()
    );
}

#[test]
fn a_scale_that_is_not_a_number_is_listed_and_the_scale_is_none() {
    let settings = Settings::from_document(&settings_doc("scale=\"HO\" lengthUnit=\"Feet\""))
        .expect("the file is read");
    assert_eq!(settings.scale, None);
    assert_eq!(settings.length_unit, Some(LengthUnit::Feet));
    let [problem] = settings.problems.as_slice() else {
        panic!("one problem expected: {:?}", settings.problems);
    };
    assert!(
        matches!(&problem.error, Error::BadValue { attribute, value, .. }
            if attribute == "scale" && value == "HO"),
        "{problem:?}"
    );
}

#[test]
fn a_length_that_is_not_a_number_is_listed_and_the_other_tracks_are_read() {
    let document = locations_doc(
        "<location id=\"1\"><track id=\"1s1\" length=\"long\"/><track id=\"1s2\" length=\"5\"/></location>\r\n\
<location id=\"2\"/>",
    );
    let places = Places::from_documents(&document, &settings_doc("")).expect("the file is read");
    assert_eq!(places.locations.len(), 2);
    let tracks = &places.location("1").expect("location").tracks;
    assert_eq!(tracks.len(), 2);
    assert_eq!(tracks[0].length, None);
    assert_eq!(tracks[1].length, Some(5));
    let [problem] = places.problems.as_slice() else {
        panic!("one problem expected: {:?}", places.problems);
    };
    assert_eq!(problem.element, tracks[0].element);
    assert!(
        matches!(&problem.error, Error::BadValue { attribute, value, .. }
            if attribute == "length" && value == "long"),
        "{problem:?}"
    );
}

#[test]
fn a_location_or_track_without_an_id_is_left_out_and_listed() {
    let body = "<location name=\"x\"/><location id=\"1\"><track name=\"y\"/><track id=\"1s1\"/></location>";
    let places =
        Places::from_documents(&locations_doc(body), &settings_doc("")).expect("the file is read");
    assert_eq!(places.locations.len(), 1);
    assert_eq!(places.locations[0].tracks.len(), 1);
    assert_eq!(places.problems.len(), 2);
    for problem in &places.problems {
        assert!(
            matches!(&problem.error, Error::MissingAttribute { attribute, .. } if *attribute == "id"),
            "{problem:?}"
        );
    }
}

#[test]
fn a_file_of_the_wrong_kind_is_refused() {
    let wrong_root = doc("<roster-config><locations/></roster-config>");
    let result = Places::from_documents(&wrong_root, &settings_doc(""));
    assert!(
        matches!(&result, Err(Error::WrongRoot { expected: "operations-config", found, .. })
            if found == "roster-config"),
        "{result:?}"
    );
    let no_locations = doc(&ops(""));
    let result = Places::from_documents(&no_locations, &settings_doc(""));
    assert!(matches!(
        result,
        Err(Error::MissingElement {
            name: "locations",
            ..
        })
    ));
    let result = Settings::from_document(&wrong_root);
    assert!(matches!(result, Err(Error::WrongRoot { .. })));
}
