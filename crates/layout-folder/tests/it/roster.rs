//! The roster: only the entries the index lists, with the fields it repeats.
//!
//! Expected values are the sentences of "The roster" in
//! `docs/reference/jmri-inventory-files.md`.

use std::path::Path;

use layout_folder::{Error, FunctionLabel, Roster, RosterAddress};

use crate::support::{DCCLOCOADDRESS_ONLY_LOCOMOTIVE, ROSTER, doc, roster_index};

fn roster() -> Roster {
    Roster::from_document(&doc(ROSTER), Path::new("/files/roster")).expect("roster is read")
}

fn read(body: &str) -> Roster {
    let document = doc(&roster_index(&format!("  <roster>\n{body}\n  </roster>")));
    Roster::from_document(&document, Path::new("/files/roster")).expect("roster is read")
}

#[test]
fn a_listed_locomotive_has_the_fields_the_index_repeats() {
    let roster = roster();
    let entry = roster.entries.first().expect("entry");
    assert_eq!(entry.id, "ATSF 3751");
    assert_eq!(entry.file_name.as_deref(), Some("ATSF 3751.xml"));
    assert_eq!(entry.road_name.as_deref(), Some("ATSF"));
    assert_eq!(entry.road_number.as_deref(), Some("3751"));
    assert_eq!(entry.maker.as_deref(), Some("Bachmann"));
    assert_eq!(entry.model.as_deref(), Some("4-8-4"));
    assert_eq!(entry.owner.as_deref(), Some("Me"));
    assert_eq!(entry.comment.as_deref(), Some("Sound & smoke"));
    assert_eq!(entry.decoder_model.as_deref(), Some("TCS WOW"));
    assert_eq!(entry.decoder_family.as_deref(), Some("WOW Sound"));
}

#[test]
fn the_dcc_address_says_whether_it_is_long() {
    let roster = roster();
    let entry = roster.entries.first().expect("entry");
    assert_eq!(
        entry.dcc_address,
        Some(RosterAddress {
            number: 3751,
            is_long: Some(true)
        })
    );
    let short = read(
        "<locomotive id=\"a\"><locoaddress><dcclocoaddress number=\"3\" longaddress=\"no\" /></locoaddress></locomotive>",
    );
    let address = short.entries.first().expect("entry").dcc_address.clone();
    assert_eq!(
        address,
        Some(RosterAddress {
            number: 3,
            is_long: Some(false)
        })
    );
}

#[test]
fn an_address_kept_only_in_dcclocoaddress_is_read_from_it() {
    let roster = read(DCCLOCOADDRESS_ONLY_LOCOMOTIVE);
    let entry = roster.entries.first().expect("entry");
    assert_eq!(entry.dcc_address, Some(dcc(3751, Some(true))));
}

#[test]
fn an_address_from_the_index_alone_does_not_say_whether_it_is_long() {
    let roster = roster();
    let entry = roster.entries.get(1).expect("entry");
    assert_eq!(
        entry.dcc_address,
        Some(RosterAddress {
            number: 3,
            is_long: None
        })
    );
}

#[test]
fn empty_attributes_mean_not_set() {
    let roster = roster();
    let entry = roster.entries.get(1).expect("entry");
    assert_eq!(entry.id, "Index only");
    assert_eq!(entry.road_name, None);
    assert_eq!(entry.road_number, None);
    assert_eq!(entry.model, None);
    assert_eq!(entry.owner, None);
    assert_eq!(entry.decoder_model, None);
    assert_eq!(entry.function_labels.len(), 0);
    assert_eq!(entry.groups.len(), 0);
    assert_eq!(entry.running_time, None);
}

#[test]
fn function_labels_have_a_number_a_latch_and_a_text() {
    let roster = roster();
    let entry = roster.entries.first().expect("entry");
    let label = |number, lockable, text: &str| FunctionLabel {
        number,
        lockable,
        text: text.into(),
    };
    assert_eq!(
        entry.function_labels,
        [label(0, true, "Headlight"), label(1, false, "Bell")]
    );
}

#[test]
fn groups_come_from_the_roster_group_keys_with_the_value_yes_and_running_time_from_the_duration() {
    let roster = read(
        "<locomotive id=\"a\"><attributepairs>\
<keyvaluepair><key>RosterGroup:Steam</key><value>yes</value></keyvaluepair>\
<keyvaluepair><key>RosterGroup:Old &amp; Slow</key><value>yes</value></keyvaluepair>\
<keyvaluepair><key>RosterGroup:Left</key><value>no</value></keyvaluepair>\
<keyvaluepair><key>My own key</key><value>yes</value></keyvaluepair>\
<keyvaluepair><key>OperatingDuration</key><value>90</value></keyvaluepair>\
<keyvaluepair><key>LastOperated</key><value>2024-01-01</value></keyvaluepair>\
</attributepairs></locomotive>",
    );
    let entry = roster.entries.first().expect("entry");
    assert_eq!(entry.groups, ["Steam", "Old & Slow"]);
    assert_eq!(entry.running_time, Some(90));
}

#[test]
fn a_duration_that_is_not_a_number_is_listed_and_the_other_entries_are_read() {
    let document = doc(&roster_index(
        "<roster><locomotive id=\"a\"><attributepairs><keyvaluepair>\
<key>OperatingDuration</key><value>a while</value></keyvaluepair></attributepairs></locomotive>\
<locomotive id=\"b\" roadName=\"B\"/></roster>",
    ));
    let roster = Roster::from_document(&document, Path::new("r")).expect("the file is read");
    assert_eq!(roster.entries.len(), 2);
    assert_eq!(roster.entries[0].running_time, None);
    assert_eq!(roster.entries[1].road_name.as_deref(), Some("B"));
    let [problem] = roster.problems.as_slice() else {
        panic!("one problem expected: {:?}", roster.problems);
    };
    assert!(
        matches!(&problem.error, Error::BadValue { value, .. } if value == "a while"),
        "{problem:?}"
    );
}

#[test]
fn a_dcc_address_that_is_not_a_number_is_listed_and_the_entry_has_no_address() {
    let document = doc(&roster_index(
        "<roster><locomotive id=\"a\" dccAddress=\"abc\" owner=\"Me\"/></roster>",
    ));
    let roster = Roster::from_document(&document, Path::new("r")).expect("the file is read");
    let entry = &roster.entries[0];
    assert_eq!(entry.dcc_address, None);
    assert_eq!(entry.owner.as_deref(), Some("Me"));
    assert!(
        matches!(&roster.problems[..], [p] if matches!(&p.error,
            Error::BadValue { attribute, .. } if attribute == "dccAddress")),
        "{:?}",
        roster.problems
    );
}

#[test]
fn a_function_label_with_no_number_is_left_out_and_listed() {
    let document = doc(&roster_index(
        "<roster><locomotive id=\"a\"><functionlabels>\
<functionlabel lockable=\"true\">Lost</functionlabel><functionlabel num=\"2\">Whistle</functionlabel>\
</functionlabels></locomotive></roster>",
    ));
    let roster = Roster::from_document(&document, Path::new("r")).expect("the file is read");
    let labels = &roster.entries[0].function_labels;
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].text, "Whistle");
    assert!(
        matches!(&roster.problems[..], [p] if matches!(&p.error,
            Error::MissingAttribute { attribute: "num", .. })),
        "{:?}",
        roster.problems
    );
}

#[test]
fn a_dropped_duplicate_is_not_read_so_its_problems_are_not_listed() {
    let document = doc(&roster_index(
        "<roster><locomotive id=\"a\"/><locomotive id=\"a\" dccAddress=\"x\"/></roster>",
    ));
    let roster = Roster::from_document(&document, Path::new("r")).expect("the file is read");
    assert_eq!(roster.clashes.len(), 1);
    assert_eq!(roster.problems.len(), 0, "{:?}", roster.problems);
}

#[test]
fn a_repeated_id_keeps_the_first_entry_and_reports_the_clash() {
    let document = doc(&roster_index(
        "<roster><locomotive id=\"a\" roadName=\"first\"/><locomotive id=\"b\"/>\
<locomotive id=\"a\" roadName=\"second\"/></roster>",
    ));
    let roster = Roster::from_document(&document, Path::new("r")).expect("the file is read");
    let ids: Vec<_> = roster.entries.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["a", "b"]);
    assert_eq!(roster.entries[0].road_name.as_deref(), Some("first"));
    let [clash] = roster.clashes.as_slice() else {
        panic!("one clash expected: {:?}", roster.clashes);
    };
    assert_eq!(clash.id, "a");
    assert_eq!(clash.kept, roster.entries[0].element);
    assert_ne!(clash.dropped, clash.kept);
}

#[test]
fn an_entry_with_no_id_or_an_empty_one_is_left_out_and_listed_once() {
    let document = doc(&roster_index(
        "<roster><locomotive/><locomotive id=\"\"/><locomotive id=\"ok\"/></roster>",
    ));
    let roster = Roster::from_document(&document, Path::new("r")).expect("the file is read");
    assert_eq!(roster.entries.len(), 1);
    assert_eq!(roster.clashes.len(), 0, "{:?}", roster.clashes);
    assert_eq!(roster.problems.len(), 2, "{:?}", roster.problems);
    for problem in &roster.problems {
        assert!(
            matches!(
                &problem.error,
                Error::MissingAttribute {
                    attribute: "id",
                    ..
                }
            ),
            "{problem:?}"
        );
    }
}

/// The address of the only entry of a roster whose `locoaddress` holds `inside`, and the roster.
fn address(inside: &str) -> (Option<RosterAddress>, Roster) {
    let body = format!(
        "<roster><locomotive id=\"a\"><locoaddress>{inside}</locoaddress></locomotive></roster>"
    );
    entry_address(&body)
}

fn entry_address(body: &str) -> (Option<RosterAddress>, Roster) {
    let roster = Roster::from_document(&doc(&roster_index(body)), Path::new("r")).expect("read");
    let found = roster
        .entries
        .first()
        .and_then(|entry| entry.dcc_address.clone());
    (found, roster)
}

fn dcc(number: u32, is_long: Option<bool>) -> RosterAddress {
    RosterAddress { number, is_long }
}

/// The one problem a roster lists, which is about this protocol (none when `protocol` is empty).
fn assert_protocol_problem(roster: &Roster, protocol: &str) {
    assert_eq!(roster.problems.len(), 1, "{:?}", roster.problems);
    let problem = roster.problems.first().expect("a problem");
    let named = match &problem.error {
        Error::BadValue {
            attribute, value, ..
        } => attribute == "protocol" && value == protocol,
        Error::MissingElement { name, .. } => *name == "protocol" && protocol.is_empty(),
        _ => false,
    };
    assert!(named, "{problem:?}");
}

#[test]
fn the_number_and_protocol_children_are_the_address_read() {
    // Reference: "Its `number` and `protocol` children are the address JMRI reads; the
    // `dcclocoaddress` element beside them (`number`, `longaddress`) is read only when there
    // is no `number` child."
    let (found, roster) = address(
        "<dcclocoaddress number=\"9\" longaddress=\"yes\" /><number>5</number><protocol>dcc_short</protocol>",
    );
    assert_eq!(found, Some(dcc(5, Some(false))));
    assert_eq!(roster.problems.len(), 0, "{:?}", roster.problems);
    let (found, _) = address(
        "<dcclocoaddress number=\"9\" longaddress=\"no\" /><number>5</number><protocol>dcc_long</protocol>",
    );
    assert_eq!(found, Some(dcc(5, Some(true))));
}

#[test]
fn dcclocoaddress_is_read_only_when_there_is_no_number_child() {
    // Reference: "the `dcclocoaddress` element beside them (`number`, `longaddress`) is read
    // only when there is no `number` child."
    let (found, _) = address("<dcclocoaddress number=\"9\" longaddress=\"yes\" />");
    assert_eq!(found, Some(dcc(9, Some(true))));
    let (found, _) = address(
        "<dcclocoaddress number=\"9\" longaddress=\"yes\" /><protocol>dcc_short</protocol>",
    );
    assert_eq!(found, Some(dcc(9, Some(true))));
    // "A `number` that is not a whole number, an empty one included, gives no address": the
    // empty `number` is there, so `dcclocoaddress` is not read.
    let (found, roster) = address("<dcclocoaddress number=\"9\" /><number></number>");
    assert_eq!(found, None);
    assert_eq!(roster.problems.len(), 0, "{:?}", roster.problems);
}

#[test]
fn dcclocoaddress_gives_an_address_only_for_a_missing_or_dcc_protocol() {
    // Reference: "Only the three `dcc` forms are DCC addresses. A protocol a reader does not
    // know gives no usable address and is never taken as DCC."
    for protocol in [
        "motorola",
        "selectrix",
        "mfx",
        "m4",
        "openlcb",
        "tmcc1",
        "tmcc2",
        "lgb",
    ] {
        let (found, roster) = address(&format!(
            "<dcclocoaddress number=\"72\" longaddress=\"yes\" /><protocol>{protocol}</protocol>"
        ));
        assert_eq!(found, None, "{protocol}");
        assert_eq!(
            roster.problems.len(),
            0,
            "{protocol}: {:?}",
            roster.problems
        );
    }
    for protocol in ["something_new", ""] {
        let (found, roster) = address(&format!(
            "<dcclocoaddress number=\"72\" longaddress=\"yes\" /><protocol>{protocol}</protocol>"
        ));
        assert_eq!(found, None, "{protocol:?}");
        assert_protocol_problem(&roster, protocol);
    }
}

#[test]
fn a_number_or_protocol_is_not_trimmed() {
    // Reference: "A `number` that is not a whole number ... gives no address" and "not one JMRI
    // knows": " 5" is not a whole number and "dcc_long " is not a protocol JMRI knows.
    let (found, roster) = address("<number> 5</number><protocol>dcc_short</protocol>");
    assert_eq!(found, None);
    assert!(
        matches!(&roster.problems[..], [p] if matches!(&p.error,
            Error::BadValue { attribute, value, .. } if attribute == "number" && value == " 5")),
        "{:?}",
        roster.problems
    );
    let (found, roster) = address("<number>5</number><protocol>dcc_long </protocol>");
    assert_eq!(found, None);
    assert_protocol_problem(&roster, "dcc_long ");
}

#[test]
fn a_number_that_is_not_a_whole_number_gives_no_address() {
    // Reference: "A `number` that is not a whole number, an empty one included, gives no
    // address."
    for written in ["3.5", "abc", "-4", "12 34"] {
        let (found, roster) = address(&format!(
            "<number>{written}</number><protocol>dcc_short</protocol>"
        ));
        assert_eq!(found, None, "{written}");
        assert!(
            matches!(&roster.problems[..], [p] if matches!(&p.error, Error::BadValue { value, .. } if value == written)),
            "{written}: {:?}",
            roster.problems
        );
    }
}

#[test]
fn the_index_attribute_is_read_only_when_there_is_no_locoaddress() {
    // Reference: "The `locomotive` element's `dccAddress` attribute is read only when there is
    // no `locoaddress`." The index alone does not say long or short.
    let (found, _) = entry_address("<roster><locomotive id=\"a\" dccAddress=\"3\"/></roster>");
    assert_eq!(found, Some(dcc(3, None)));
    let (found, _) = entry_address(
        "<roster><locomotive id=\"a\" dccAddress=\"3\"><locoaddress/></locomotive></roster>",
    );
    assert_eq!(found, None);
}

#[test]
fn a_whole_number_with_a_missing_empty_or_unknown_protocol_gives_no_address_and_a_problem() {
    // Reference: "A whole `number` whose `protocol` is missing, empty or not one JMRI knows
    // ... a reader takes such an entry as having no address".
    for (inside, protocol) in [
        ("<number>5</number>", ""),
        ("<number>5</number><protocol></protocol>", ""),
        (
            "<number>5</number><protocol>something_new</protocol>",
            "something_new",
        ),
    ] {
        let (found, roster) = address(inside);
        assert_eq!(found, None, "{inside}");
        assert_protocol_problem(&roster, protocol);
    }
}

#[test]
fn only_the_three_dcc_forms_are_dcc_addresses() {
    // Reference: "Only the three `dcc` forms are DCC addresses." A protocol JMRI knows that is
    // not DCC is a valid entry with no DCC address: it is not a problem.
    for protocol in [
        "selectrix",
        "motorola",
        "mfx",
        "m4",
        "openlcb",
        "tmcc1",
        "tmcc2",
        "lgb",
    ] {
        let (found, roster) = address(&format!(
            "<dcclocoaddress number=\"72\" longaddress=\"yes\" /><number>72</number><protocol>{protocol}</protocol>"
        ));
        assert_eq!(found, None, "{protocol}");
        assert_eq!(
            roster.problems.len(),
            0,
            "{protocol}: {:?}",
            roster.problems
        );
    }
}

#[test]
fn dcc_short_and_dcc_long_say_which_and_plain_dcc_does_not() {
    // Reference: "`dcc_short` is a short address and `dcc_long` a long one. A plain `dcc` does
    // not settle it: ... so a reader treats it as not said."
    let cases = [
        ("dcc_short", "3", Some(false)),
        ("dcc_long", "3751", Some(true)),
        ("dcc", "3", None),
        ("dcc", "128", None),
    ];
    for (protocol, number, is_long) in cases {
        let (found, roster) = address(&format!(
            "<number>{number}</number><protocol>{protocol}</protocol>"
        ));
        let expected = dcc(number.parse().expect("a number"), is_long);
        assert_eq!(found, Some(expected), "{protocol} {number}");
        assert_eq!(roster.problems.len(), 0, "{:?}", roster.problems);
    }
}

#[test]
fn in_dcclocoaddress_only_yes_means_long() {
    // Reference: "In `dcclocoaddress`, `longaddress="yes"` means long; any other value, or
    // none, means short."
    for (written, long) in [("yes", true), ("no", false), ("true", false), ("1", false)] {
        let (found, roster) = address(&format!(
            "<dcclocoaddress number=\"3\" longaddress=\"{written}\" />"
        ));
        assert_eq!(found, Some(dcc(3, Some(long))), "{written}");
        assert_eq!(roster.problems.len(), 0, "{written}: {:?}", roster.problems);
    }
    let (found, _) = address("<dcclocoaddress number=\"3\" />");
    assert_eq!(found, Some(dcc(3, Some(false))));
}

#[test]
fn an_unreadable_longaddress_gives_no_address() {
    // Long address 3 and short address 3 are different locomotives, so a `longaddress` that
    // cannot be read must not be taken as short.
    let (found, roster) = address("<dcclocoaddress number=\"3\" longaddress=\"&bogus;\" />");
    assert_eq!(found, None);
    assert_eq!(roster.problems.len(), 1, "{:?}", roster.problems);
}

#[test]
fn a_function_label_whose_number_is_not_a_number_gives_one_problem() {
    let document = doc(&roster_index(
        "<roster><locomotive id=\"a\"><functionlabels>\
<functionlabel num=\"abc\">Lost</functionlabel><functionlabel num=\"2\">Whistle</functionlabel>\
</functionlabels></locomotive></roster>",
    ));
    let roster = Roster::from_document(&document, Path::new("r")).expect("the file is read");
    assert_eq!(roster.entries[0].function_labels.len(), 1);
    let [problem] = roster.problems.as_slice() else {
        panic!("one problem expected: {:?}", roster.problems);
    };
    assert!(
        matches!(&problem.error, Error::BadValue { attribute, value, .. } if attribute == "num" && value == "abc"),
        "{problem:?}"
    );
}

#[test]
fn a_problem_with_the_decoder_is_listed_against_the_decoder_element() {
    let document = doc(&roster_index(
        "<roster><locomotive id=\"a\"><decoder model=\"&bogus;\" family=\"F\"/></locomotive></roster>",
    ));
    let roster = Roster::from_document(&document, Path::new("r")).expect("the file is read");
    let decoder = document
        .child_named(roster.entries[0].element, "decoder")
        .expect("decoder");
    assert_eq!(roster.entries[0].decoder_family.as_deref(), Some("F"));
    let [problem] = roster.problems.as_slice() else {
        panic!("one problem expected: {:?}", roster.problems);
    };
    assert_eq!(problem.element, decoder);
}

#[test]
fn the_per_locomotive_file_is_named_in_the_roster_files_folder() {
    let roster = roster();
    let entry = roster.entries.first().expect("entry");
    assert_eq!(
        entry.file_path.as_deref(),
        Some(Path::new("/files/roster/ATSF 3751.xml"))
    );
    let no_file = read("<locomotive id=\"a\"/>");
    assert_eq!(no_file.entries.first().expect("entry").file_path, None);
}

#[test]
fn a_file_name_that_leaves_the_roster_folder_is_listed_and_not_given_a_path() {
    for name in ["../x.xml", "a/../../x.xml", "/etc/x.xml"] {
        let body = format!("<roster><locomotive id=\"a\" fileName=\"{name}\"/></roster>");
        let roster = Roster::from_document(&doc(&roster_index(&body)), Path::new("r"))
            .expect("the file is read");
        let entry = &roster.entries[0];
        assert_eq!(entry.file_name.as_deref(), Some(name));
        assert_eq!(entry.file_path, None, "{name}");
        assert!(
            matches!(&roster.problems[..], [p] if matches!(&p.error,
                Error::BadValue { attribute, .. } if attribute == "fileName")),
            "{name} gave {:?}",
            roster.problems
        );
    }
}

#[test]
fn only_the_locomotives_the_index_lists_are_entries() {
    // Another file in the roster's folder, which the index does not list, is never named.
    let roster = Roster::from_document(&doc(ROSTER), Path::new("/files/roster")).expect("read");
    let ids: Vec<&str> = roster.entries.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["ATSF 3751", "Index only"]);
    let paths: Vec<Option<&Path>> = roster
        .entries
        .iter()
        .map(|e| e.file_path.as_deref())
        .collect();
    assert_eq!(
        paths,
        [
            Some(Path::new("/files/roster/ATSF 3751.xml")),
            Some(Path::new("/files/roster/Index only.xml"))
        ]
    );
}

#[test]
fn a_locomotive_outside_the_roster_element_is_not_an_entry() {
    let document = doc(&roster_index(
        "<roster><locomotive id=\"a\"/></roster><other><locomotive id=\"b\"/></other>",
    ));
    let roster = Roster::from_document(&document, Path::new("r")).expect("read");
    assert_eq!(roster.entries.len(), 1);
}

#[test]
fn a_file_of_the_wrong_kind_is_refused() {
    let result = Roster::from_document(&doc("<operations-config/>"), Path::new("r"));
    assert!(
        matches!(
            &result,
            Err(Error::WrongRoot {
                expected: "roster-config",
                ..
            })
        ),
        "{result:?}"
    );
    let result = Roster::from_document(&doc("<roster-config/>"), Path::new("r"));
    assert!(matches!(
        result,
        Err(Error::MissingElement { name: "roster", .. })
    ));
}
