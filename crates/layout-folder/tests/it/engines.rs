//! Operations locomotives: the fields and the values that belong to the model.
//!
//! Expected values are the sentences of "Locomotives in Operations" in
//! `docs/reference/jmri-inventory-files.md`.

use layout_folder::{Engines, Error, Whereabouts};

use crate::support::{ENGINES, doc, engines_doc};

fn engines() -> Engines {
    Engines::from_document(&doc(ENGINES)).expect("engines are read")
}

fn read(engines: &[&str]) -> Engines {
    Engines::from_document(&engines_doc(&engines.join("\r\n"))).expect("engines are read")
}

#[test]
fn an_engine_has_its_road_number_owner_place_and_consist() {
    let engines = engines();
    let first = engines.get("UP100").expect("engine");
    assert_eq!(first.stock.road_name.as_deref(), Some("UP"));
    assert_eq!(first.stock.road_number.as_deref(), Some("100"));
    assert_eq!(first.stock.owner.as_deref(), Some("Me"));
    assert_eq!(first.model.as_deref(), Some("GP38"));
    assert_eq!(
        first.stock.whereabouts,
        Whereabouts::Track {
            location: "2".into(),
            track: "2s1".into()
        }
    );
    assert_eq!(first.consist, None);

    let second = engines.get("UP101").expect("engine");
    assert_eq!(second.consist.as_deref(), Some("Pair"));
    assert_eq!(second.lead_consist.as_deref(), Some("UP100"));
    assert_eq!(second.stock.whereabouts, Whereabouts::Nowhere);
}

#[test]
fn the_key_is_the_road_name_and_number_joined_and_the_first_of_a_clash_wins() {
    let engines = read(&[
        "<engine id=\"STALE\" roadName=\"CN\" roadNumber=\"W1\" comment=\"first\" />",
        "<engine roadName=\"CNW\" roadNumber=\"1\" comment=\"second\" />",
    ]);
    assert_eq!(engines.items().len(), 1);
    assert_eq!(
        engines.get("CNW1").expect("kept").stock.comment.as_deref(),
        Some("first")
    );
    assert!(engines.get("STALE").is_none());
    assert_eq!(engines.clashes.len(), 1);
}

#[test]
fn every_engine_of_a_model_takes_the_values_of_the_last_one_read() {
    let engines = engines();
    // UP100 says 55 feet and 120 tons; UP101, read after it, says 56 and 121.
    for id in ["UP100", "UP101"] {
        let engine = engines.get(id).expect("engine");
        assert_eq!(engine.length.as_deref(), Some("56"), "{id}");
        assert_eq!(engine.weight_tons.as_deref(), Some("121"), "{id}");
        assert_eq!(engine.hp.as_deref(), Some("2000"), "{id}");
        assert_eq!(engine.engine_type.as_deref(), Some("Diesel"), "{id}");
        assert!(!engine.b_unit, "{id}");
    }
}

#[test]
fn the_type_hp_and_cab_less_flag_are_the_models_too() {
    let engines = read(&[
        "<engine roadName=\"A\" roadNumber=\"1\" model=\"M\" type=\"Diesel\" hp=\"1500\" bUnit=\"false\" />",
        "<engine roadName=\"A\" roadNumber=\"2\" model=\"M\" type=\"Electric\" hp=\"3000\" bUnit=\"true\" />",
        "<engine roadName=\"A\" roadNumber=\"3\" model=\"N\" type=\"Steam\" hp=\"700\" bUnit=\"false\" />",
    ]);
    let first = engines.get("A1").expect("engine");
    assert_eq!(first.engine_type.as_deref(), Some("Electric"));
    assert_eq!(first.hp.as_deref(), Some("3000"));
    assert!(first.b_unit);
    let other_model = engines.get("A3").expect("engine");
    assert_eq!(other_model.engine_type.as_deref(), Some("Steam"));
    assert!(!other_model.b_unit);
}

#[test]
fn an_engine_with_no_model_keeps_its_type_and_length_and_has_no_hp_weight_or_cab_less_flag() {
    let engines = engines();
    let steam = engines.get("BN7").expect("engine");
    assert_eq!(steam.model, None);
    assert_eq!(steam.engine_type.as_deref(), Some("Steam"));
    assert_eq!(steam.length.as_deref(), Some("60"));
    // The file says 900, 80 and true; JMRI drops them and writes them back empty.
    assert_eq!(steam.hp, None);
    assert_eq!(steam.weight_tons, None);
    assert!(!steam.b_unit);
}

#[test]
fn engines_with_no_model_do_not_share_values_with_each_other() {
    let engines = read(&[
        "<engine roadName=\"A\" roadNumber=\"1\" type=\"Diesel\" length=\"50\" />",
        "<engine roadName=\"A\" roadNumber=\"2\" model=\"\" type=\"Steam\" length=\"60\" />",
    ]);
    assert_eq!(
        engines.get("A1").expect("engine").length.as_deref(),
        Some("50")
    );
    assert_eq!(
        engines.get("A2").expect("engine").length.as_deref(),
        Some("60")
    );
}

#[test]
fn a_bad_cab_less_flag_is_listed_once_and_the_rest_of_the_file_is_read() {
    let engines = read(&[
        "<engine roadName=\"A\" roadNumber=\"1\" model=\"M\" bUnit=\"1\" hp=\"900\" />",
        "<engine roadName=\"A\" roadNumber=\"2\" />",
    ]);
    assert_eq!(engines.items().len(), 2);
    assert_eq!(
        engines.get("A1").expect("engine").hp.as_deref(),
        Some("900")
    );
    let [problem] = engines.problems.as_slice() else {
        panic!("one problem expected: {:?}", engines.problems);
    };
    assert!(
        matches!(&problem.error, Error::BadValue { attribute, .. } if attribute == "bUnit"),
        "{problem:?}"
    );
}

#[test]
fn a_cloned_engine_is_a_stand_in_and_its_original_is_shown_at_its_place() {
    let engines = read(&[
        "<engine roadName=\"UP\" roadNumber=\"5\" locationId=\"2\" secLocationId=\"2s1\" destinationId=\"3\" />",
        "<engine roadName=\"UP\" roadNumber=\"5-(Clone)0001\" clone=\"true\" locationId=\"1\" secLocationId=\"1s1\" />",
    ]);
    assert_eq!(engines.items().len(), 1);
    let stand_in = engines.stand_ins().first().expect("stand-in");
    assert_eq!(stand_in.original_id.as_deref(), Some("UP5"));
    let original = engines.original_of(stand_in).expect("original");
    assert_eq!(original.stock.planned_move, ["destinationId", "clone"]);
    assert_eq!(
        engines.effective_whereabouts(original),
        Whereabouts::Track {
            location: "1".into(),
            track: "1s1".into()
        }
    );
}

#[test]
fn a_file_of_the_wrong_kind_is_refused() {
    let result = Engines::from_document(&doc("<roster-config/>"));
    assert!(matches!(result, Err(Error::WrongRoot { .. })), "{result:?}");
    let result = Engines::from_document(&doc(&crate::support::ops("  <models/>")));
    assert!(matches!(
        result,
        Err(Error::MissingElement {
            name: "engines",
            ..
        })
    ));
}
