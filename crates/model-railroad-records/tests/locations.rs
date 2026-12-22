//! Each test checks either a rule from "Locations and tracks" in
//! `docs/reference/jmri-inventory-files.md` or how a value that cannot be read
//! is handled.

use model_railroad_records::{Location, OperationsFileError, Track, TrackType, read_locations};

fn read(locations: &str) -> Result<Vec<Location>, OperationsFileError> {
    let file = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<?xml-stylesheet type="text/xsl" href="/xml/XSLT/operations-locations.xsl"?>
<!DOCTYPE operations-config SYSTEM "/xml/DTD/operations-locations.dtd">
<operations-config>
  <locations>{locations}</locations>
  <schedules />
</operations-config>
"#
    );
    read_locations(file.as_bytes())
}

fn tracks(tracks: &str) -> Result<Vec<Track>, OperationsFileError> {
    let locations = read(&format!(
        r#"<location id="1" name="Shelf">{tracks}</location>"#
    ))?;
    Ok(locations
        .into_iter()
        .flat_map(|location| location.tracks)
        .collect())
}

#[test]
fn a_location_has_its_id_name_comment_and_tracks() {
    let locations = read(
        r#"<location id="7" name="Basement shelf" comment="Left of the &lt;b&gt;door&lt;/b&gt;" ops="1">
             <types><carType name="Boxcar" /></types>
             <track id="7s1" name="Box A" trackType="Yard" length="300" moves="0" />
             <track id="7s2" name="Box B" trackType="Spur" length="10000" moves="0" />
           </location>
           <location id="8" name="Attic" />"#,
    )
    .unwrap();
    assert_eq!(locations.len(), 2);
    let shelf = &locations[0];
    assert_eq!(shelf.id, "7");
    assert_eq!(shelf.name, "Basement shelf");
    assert_eq!(shelf.comment, "Left of the <b>door</b>");
    let track_names: Vec<&str> = shelf
        .tracks
        .iter()
        .map(|track| track.name.as_str())
        .collect();
    assert_eq!(track_names, ["Box A", "Box B"]);
    assert_eq!(shelf.tracks[1].length, Some(10000));
    let attic = Location {
        id: "8".to_owned(),
        name: "Attic".to_owned(),
        comment: String::new(),
        tracks: Vec::new(),
    };
    assert_eq!(locations[1], attic);
}

#[test]
fn a_track_has_its_id_name_type_and_length() {
    let tracks = tracks(r#"<track id="12s3" name="Drawer 3" trackType="Staging" length="250" />"#);
    let expected = Track {
        id: "12s3".to_owned(),
        name: "Drawer 3".to_owned(),
        track_type: Some(TrackType::Staging),
        length: Some(250),
    };
    assert_eq!(tracks.unwrap(), [expected]);
}

#[test]
fn every_track_type_is_recognized() {
    let types = [
        ("Spur", TrackType::Spur),
        ("Yard", TrackType::Yard),
        ("Interchange", TrackType::Interchange),
        ("Staging", TrackType::Staging),
    ];

    for (written, track_type) in types {
        let tracks = tracks(&format!(r#"<track id="1s1" trackType="{written}" />"#)).unwrap();
        assert_eq!(tracks[0].track_type, Some(track_type));
    }
}

#[test]
fn an_older_loc_type_is_read_and_siding_means_spur() {
    let spur = tracks(r#"<track id="1s1" locType="Siding" />"#).unwrap();
    assert_eq!(spur[0].track_type, Some(TrackType::Spur));
    let yard = tracks(r#"<track id="1s1" locType="Yard" />"#).unwrap();
    assert_eq!(yard[0].track_type, Some(TrackType::Yard));
}

#[test]
fn track_type_wins_over_loc_type() {
    let tracks = tracks(r#"<track id="1s1" trackType="Yard" locType="Siding" />"#).unwrap();
    assert_eq!(tracks[0].track_type, Some(TrackType::Yard));
}

#[test]
fn a_missing_or_unreadable_value_is_left_empty() {
    let tracks = tracks(r#"<track trackType="yard" length="long" />"#);
    let expected = Track {
        id: String::new(),
        name: String::new(),
        track_type: None,
        length: None,
    };
    assert_eq!(tracks.unwrap(), [expected]);
}

#[test]
fn a_file_that_is_not_well_formed_xml_is_an_error() {
    let error = read(r#"<location id="1">"#).unwrap_err();
    assert!(matches!(error, OperationsFileError::NotXml { .. }));
    let message = error.to_string();
    assert!(message.starts_with("OperationsLocationRoster.xml is not well-formed XML: "));
}

#[test]
fn a_file_that_is_not_utf8_is_an_error() {
    let error = read_locations(b"<operations-config>\xff</operations-config>").unwrap_err();
    assert!(matches!(error, OperationsFileError::NotUtf8 { .. }));
    let message = error.to_string();
    assert!(message.starts_with("OperationsLocationRoster.xml is not UTF-8 text: "));
}

#[test]
fn a_file_whose_root_is_not_operations_config_is_an_error() {
    let error = read_locations(b"<roster-config />").unwrap_err();
    assert!(
        matches!(error, OperationsFileError::WrongRoot { ref root, .. } if root == "roster-config")
    );
    assert_eq!(
        error.to_string(),
        "the file given as OperationsLocationRoster.xml is not a JMRI Operations file: \
         its root element is roster-config, not operations-config"
    );
}

#[test]
fn a_file_with_no_locations_element_is_an_error() {
    let error = read_locations(b"<operations-config><cars /></operations-config>").unwrap_err();
    assert_eq!(
        error.to_string(),
        "the file given as OperationsLocationRoster.xml has no locations element, \
         so it is some other Operations file"
    );
}
