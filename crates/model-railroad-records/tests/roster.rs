//! Tests for reading the roster that [JMRI](https://www.jmri.org/) saves. See
//! `docs/reference/jmri-inventory-files.md` for the format of the roster file.

use model_railroad_records::{RecordFileError, RosterAddress, RosterEntry, read_roster};

fn read(locomotives: &str) -> Result<Vec<RosterEntry>, RecordFileError> {
    let file = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<?xml-stylesheet type="text/xsl" href="/xml/XSLT/example.xsl"?>
<roster-config xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
    xsi:noNamespaceSchemaLocation="https://www.jmri.org/example.xsd">
  <roster>{locomotives}</roster>
  <rosterGroup />
</roster-config>
"#
    );
    read_roster(file.as_bytes())
}

fn entry_with_id(id: &str) -> RosterEntry {
    RosterEntry {
        id: id.to_owned(),
        file_name: String::new(),
        road_name: String::new(),
        road_number: String::new(),
        maker: String::new(),
        model: String::new(),
        owner: String::new(),
        comment: String::new(),
        decoder_family: String::new(),
        decoder_model: String::new(),
        address: None,
    }
}

fn address(locomotive: &str) -> Result<Option<RosterAddress>, RecordFileError> {
    let entries = read(locomotive)?;
    assert_eq!(entries.len(), 1);
    Ok(entries.into_iter().find_map(|entry| entry.address))
}

#[test]
fn an_entry_has_its_names_maker_model_owner_comment_decoder_and_address() {
    let entries = read(
        r#"<locomotive id="Blue Geep" fileName="Blue_Geep.xml" roadName="ATSF"
                roadNumber="2650" mfg="Maker A" model="GP7" owner="Owner A"
                comment="Runs &lt;b&gt;well&lt;/b&gt;" maxSpeed="100">
             <decoder model="Decoder A" family="Family A" comment="Loud" maxFnNum="28" />
             <locoaddress><number>2650</number><protocol>dcc_long</protocol></locoaddress>
             <functionlabels />
           </locomotive>"#,
    )
    .unwrap();
    let expected = RosterEntry {
        id: "Blue Geep".to_owned(),
        file_name: "Blue_Geep.xml".to_owned(),
        road_name: "ATSF".to_owned(),
        road_number: "2650".to_owned(),
        maker: "Maker A".to_owned(),
        model: "GP7".to_owned(),
        owner: "Owner A".to_owned(),
        comment: "Runs <b>well</b>".to_owned(),
        decoder_family: "Family A".to_owned(),
        decoder_model: "Decoder A".to_owned(),
        address: Some(RosterAddress::Long(2650)),
    };
    assert_eq!(entries, [expected]);
}

#[test]
fn every_line_break_mark_in_a_comment_becomes_a_line_break() {
    let entries = read(
        r#"<locomotive id="A" comment="Oiled&lt;?p?&gt;&lt;?p?&gt;New couplers&lt;?p?&gt;" />"#,
    )
    .unwrap();
    assert_eq!(entries[0].comment, "Oiled\n\nNew couplers\n");
}

#[test]
fn an_entry_with_only_an_id_has_empty_text_for_the_rest() {
    let entries = read(r#"<locomotive id="A" />"#).unwrap();
    assert_eq!(entries, [entry_with_id("A")]);
}

#[test]
fn a_decoder_with_only_one_value_has_empty_text_for_the_other() {
    let entries = read(
        r#"<locomotive id="A"><decoder family="Family A" /></locomotive>
           <locomotive id="B"><decoder model="Decoder B" /></locomotive>"#,
    )
    .unwrap();
    let only_family = RosterEntry {
        decoder_family: "Family A".to_owned(),
        ..entry_with_id("A")
    };
    let only_model = RosterEntry {
        decoder_model: "Decoder B".to_owned(),
        ..entry_with_id("B")
    };
    assert_eq!(entries, [only_family, only_model]);
}

#[test]
fn number_and_protocol_are_used_before_dcclocoaddress_and_dcc_address() {
    let address = address(
        r#"<locomotive dccAddress="5">
             <locoaddress>
               <dcclocoaddress number="4" longaddress="yes" />
               <number>3</number><protocol>dcc_short</protocol>
             </locoaddress>
           </locomotive>"#,
    );
    assert_eq!(address.unwrap(), Some(RosterAddress::Short(3)));
}

#[test]
fn the_protocol_makes_a_dcc_address_short_or_long() {
    let protocols = [
        ("dcc_short", RosterAddress::Short(3)),
        ("dcc_long", RosterAddress::Long(3)),
        ("dcc", RosterAddress::Unspecified(3)),
    ];

    for (protocol, expected) in protocols {
        let address = address(&format!(
            r"<locomotive>
                 <locoaddress><number>3</number><protocol>{protocol}</protocol></locoaddress>
               </locomotive>"
        ));
        assert_eq!(address.unwrap(), Some(expected), "{protocol}");
    }
}

#[test]
fn a_protocol_that_is_unknown_or_from_another_system_gives_no_address() {
    for protocol in ["selectrix", "openlcb", "tmcc1", "dcc_new"] {
        let address = address(&format!(
            r#"<locomotive dccAddress="5">
                 <locoaddress>
                   <dcclocoaddress number="4" longaddress="no" />
                   <number>3</number><protocol>{protocol}</protocol>
                 </locoaddress>
               </locomotive>"#
        ));
        assert_eq!(address.unwrap(), None, "{protocol}");
    }
}

#[test]
fn a_number_with_a_missing_or_empty_protocol_gives_no_address() {
    for protocol in ["", "<protocol />", "<protocol></protocol>"] {
        let address = address(&format!(
            r#"<locomotive dccAddress="5">
                 <locoaddress>
                   <dcclocoaddress number="4" longaddress="no" />
                   <number>3</number>{protocol}
                 </locoaddress>
               </locomotive>"#
        ));
        assert_eq!(address.unwrap(), None, "{protocol}");
    }
}

#[test]
fn a_number_that_is_not_a_whole_number_gives_no_address() {
    for number in ["", "three", "3.5", " 3", "3 "] {
        let address = address(&format!(
            r#"<locomotive dccAddress="5">
                 <locoaddress>
                   <dcclocoaddress number="4" longaddress="no" />
                   <number>{number}</number><protocol>dcc_short</protocol>
                 </locoaddress>
               </locomotive>"#
        ));
        assert_eq!(address.unwrap(), None, "{number}");
    }
}

#[test]
fn dcclocoaddress_is_read_when_there_is_no_number_element() {
    let address = address(
        r#"<locomotive dccAddress="5">
             <locoaddress><dcclocoaddress number="4" longaddress="yes" /></locoaddress>
           </locomotive>"#,
    );
    assert_eq!(address.unwrap(), Some(RosterAddress::Long(4)));
}

#[test]
fn the_protocol_is_ignored_when_there_is_no_number_element() {
    for protocol in ["selectrix", "dcc_short", ""] {
        let address = address(&format!(
            r#"<locomotive>
                 <locoaddress>
                   <dcclocoaddress number="4" longaddress="yes" />
                   <protocol>{protocol}</protocol>
                 </locoaddress>
               </locomotive>"#
        ));
        assert_eq!(address.unwrap(), Some(RosterAddress::Long(4)), "{protocol}");
    }
}

#[test]
fn a_longaddress_other_than_yes_means_short() {
    for longaddress in [
        "",
        r#"longaddress="""#,
        r#"longaddress="no""#,
        r#"longaddress="true""#,
    ] {
        let address = address(&format!(
            r#"<locomotive>
                 <locoaddress><dcclocoaddress number="4" {longaddress} /></locoaddress>
               </locomotive>"#
        ));
        assert_eq!(
            address.unwrap(),
            Some(RosterAddress::Short(4)),
            "{longaddress}"
        );
    }
}

#[test]
fn a_dcclocoaddress_with_no_whole_number_gives_no_address() {
    for number in ["", r#"number="""#, r#"number="four""#] {
        let address = address(&format!(
            r#"<locomotive dccAddress="5">
                 <locoaddress><dcclocoaddress {number} longaddress="yes" /></locoaddress>
               </locomotive>"#
        ));
        assert_eq!(address.unwrap(), None, "{number}");
    }
}

#[test]
fn an_empty_locoaddress_gives_no_address() {
    let address = address(r#"<locomotive dccAddress="5"><locoaddress /></locomotive>"#);
    assert_eq!(address.unwrap(), None);
}

#[test]
fn dcc_address_alone_does_not_say_short_or_long() {
    let address = address(r#"<locomotive dccAddress="5" />"#);
    assert_eq!(address.unwrap(), Some(RosterAddress::Unspecified(5)));
}

#[test]
fn a_dcc_address_that_is_not_a_whole_number_gives_no_address() {
    for number in ["", "five", " 5", "5 "] {
        let address = address(&format!(r#"<locomotive dccAddress="{number}" />"#));
        assert_eq!(address.unwrap(), None, "{number}");
    }
}

#[test]
fn a_number_too_large_for_dcc_is_returned_as_written() {
    let address = address(
        r"<locomotive>
             <locoaddress><number>20000</number><protocol>dcc_long</protocol></locoaddress>
           </locomotive>",
    );
    assert_eq!(address.unwrap(), Some(RosterAddress::Long(20000)));
}

#[test]
fn entries_are_in_the_order_of_the_file() {
    let entries =
        read(r#"<locomotive id="C" /><locomotive id="A" /><locomotive id="B" />"#).unwrap();
    let ids: Vec<&str> = entries.iter().map(|entry| entry.id.as_str()).collect();
    assert_eq!(ids, ["C", "A", "B"]);
}

#[test]
fn an_older_file_with_a_document_type_line_is_read() {
    let entries = read_roster(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE roster-config SYSTEM "/xml/DTD/example.dtd">
<roster-config><roster><locomotive id="A" /></roster></roster-config>"#,
    )
    .unwrap();
    assert_eq!(entries, [entry_with_id("A")]);
}

#[test]
fn a_file_that_is_not_well_formed_xml_is_an_error() {
    let error = read(r#"<locomotive id="A">"#).unwrap_err();
    assert!(matches!(error, RecordFileError::NotXml { .. }));
    let message = error.to_string();
    assert!(message.starts_with("roster.xml is not well-formed XML: "));
}

#[test]
fn a_file_that_is_not_utf8_is_an_error() {
    let error = read_roster(b"<roster-config>\xff</roster-config>").unwrap_err();
    assert!(matches!(error, RecordFileError::NotUtf8 { .. }));
    let message = error.to_string();
    assert!(message.starts_with("roster.xml is not UTF-8 text: "));
}

#[test]
fn an_operations_file_is_an_error() {
    let error = read_roster(b"<operations-config><engines /></operations-config>").unwrap_err();
    assert_eq!(
        error.to_string(),
        "roster.xml should have the root element roster-config, but it has operations-config"
    );
}

#[test]
fn a_file_with_no_roster_element_is_an_error() {
    let error = read_roster(b"<roster-config><rosterGroup /></roster-config>").unwrap_err();
    assert_eq!(error.to_string(), "roster.xml has no roster element");
}
