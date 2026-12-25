//! These tests add locomotives to the files that [JMRI](https://www.jmri.org/)
//! saves. The expected text comes from "Lists of names", "A new locomotive",
//! and "Locomotives in Operations" in `docs/reference/jmri-inventory-files.md`.

use jmri_records::{
    EditError, LocomotiveEditError, LocomotiveFiles, NewLocomotive, Place, RollingStock,
    add_locomotives, read_locomotives,
};

const ENGINE_FILE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE operations-config SYSTEM "/xml/DTD/operations-engines.dtd">
<operations-config>
  <models>
    <model name="GP7" />
  </models>
  <types>
    <type name="Diesel" />
  </types>
  <lengths>
    <length value="56" />
  </lengths>
  <newConsists />
  <engines>
    <engine id="PHW10" roadName="PHW" roadNumber="10" type="Diesel" length="50" weightTons="110" model="GP7" hp="900" bUnit="false" />
    <engine id="PHW12" roadName="PHW" roadNumber="12" type="Diesel" length="56" weightTons="120" model="GP7" hp="1500" bUnit="false" />
    <engine id="PHW20" roadName="PHW" roadNumber="20" type="Steam" length="80" model="" hp="" bUnit="false" />
  </engines>
</operations-config>
"#;

const NAMES_FILE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<operations-config>
  <roads>
    <road name="PHW" />
  </roads>
  <colors />
  <owners>
    <owner name="Lee" />
  </owners>
  <cars />
</operations-config>
"#;

/// A locomotive with only a road name, a road number, and a model.
fn bare<'a>(road_number: &'a str, model: &'a str) -> NewLocomotive<'a> {
    NewLocomotive {
        common: RollingStock {
            road_name: "PHW".to_owned(),
            road_number: road_number.to_owned(),
            owner: "Lee".to_owned(),
            ..RollingStock::default()
        },
        model,
        ..NewLocomotive::default()
    }
}

fn added(locomotives: &[NewLocomotive<'_>]) -> Result<LocomotiveFiles, LocomotiveEditError> {
    add_locomotives(ENGINE_FILE.as_bytes(), NAMES_FILE.as_bytes(), locomotives)
}

/// The line of the locomotive that has this ID.
fn line<'a>(files: &'a LocomotiveFiles, id: &str) -> &'a str {
    let start = format!("<engine id=\"{id}\"");
    files
        .engine_file
        .lines()
        .map(str::trim_start)
        .find(|line| line.starts_with(&start))
        .unwrap_or_default()
}

#[test]
fn a_new_locomotive_is_written_as_jmri_writes_it() {
    let electric = NewLocomotive {
        common: RollingStock {
            type_name: "Electric".to_owned(),
            length: Some(71),
            color: "Silver".to_owned(),
            built: "1934".to_owned(),
            owner: "Kim".to_owned(),
            comment: "Runs well".to_owned(),
            place: Some(Place {
                location_id: "4".to_owned(),
                track_id: Some("4s1".to_owned()),
            }),
            out_of_service: true,
            ..bare("14", "GG1").common
        },
        horsepower: Some(4620),
        weight_tons: Some(238),
        b_unit: Some(false),
        ..bare("14", "GG1")
    };

    let files = added(&[electric]).unwrap();

    // The expected line is the example under "A new locomotive".
    assert_eq!(
        line(&files, "PHW14"),
        r#"<engine id="PHW14" roadName="PHW" roadNumber="14" type="Electric" length="71" color="Silver" weightTons="238" built="1934" locationId="4" secLocationId="4s1" moves="0" date="" selected="false" owner="Kim" outOfService="true" comment="Runs well" model="GG1" hp="4620" bUnit="false" />"#
    );
}

#[test]
fn new_names_go_into_the_lists_of_both_files() {
    let electric = NewLocomotive {
        common: RollingStock {
            road_name: "ABC".to_owned(),
            type_name: "Electric".to_owned(),
            length: Some(71),
            color: "Silver".to_owned(),
            owner: String::new(),
            ..bare("1", "GG1").common
        },
        ..bare("1", "GG1")
    };

    let files = added(&[electric]).unwrap();

    assert!(
        files
            .engine_file
            .contains("<model name=\"GG1\" />\n    <model name=\"GP7\" />")
    );
    assert!(
        files
            .engine_file
            .contains("<type name=\"Diesel\" />\n    <type name=\"Electric\" />")
    );
    assert!(
        files
            .engine_file
            .contains("<length value=\"56\" />\n    <length value=\"71\" />")
    );
    assert!(
        files
            .car_file
            .contains("<road name=\"ABC\" />\n    <road name=\"PHW\" />")
    );
    assert!(
        files
            .car_file
            .contains("<colors>\n    <color name=\"Silver\" />\n  </colors>")
    );
    assert!(
        files
            .car_file
            .contains("<owner name=\"\" />\n    <owner name=\"Lee\" />")
    );
}

#[test]
fn new_locomotives_go_where_their_ids_sort() {
    let files = added(&[bare("9", "GP7"), bare("11", "GP7")]).unwrap();
    let ids: Vec<_> = read_locomotives(files.engine_file.as_bytes())
        .unwrap()
        .entries
        .iter()
        .map(|locomotive| locomotive.common.key())
        .collect();

    assert_eq!(ids, ["PHW10", "PHW11", "PHW12", "PHW20", "PHW9"]);
}

#[test]
fn new_locomotives_for_the_same_spot_are_written_in_the_order_of_their_ids() {
    let files = added(&[bare("14", "GP7"), bare("13", "GP7")]).unwrap();
    let text = &files.engine_file;

    assert!(text.find("id=\"PHW13\"").unwrap() < text.find("id=\"PHW14\"").unwrap());
}

#[test]
fn a_locomotive_of_a_known_model_takes_the_last_values_of_that_model() {
    let files = added(&[bare("14", "GP7")]).unwrap();

    assert_eq!(
        line(&files, "PHW14"),
        r#"<engine id="PHW14" roadName="PHW" roadNumber="14" type="Diesel" length="56" weightTons="120" moves="0" date="" selected="false" owner="Lee" model="GP7" hp="1500" bUnit="false" />"#
    );
    assert_eq!(
        line(&files, "PHW10"),
        ENGINE_FILE
            .lines()
            .find(|line| line.contains("PHW10"))
            .unwrap()
            .trim_start()
    );
}

/// Adds one GP7 to a file and expects the error about changing the model.
fn assert_changes_gp7(file: &str, new: NewLocomotive<'_>) {
    let result = add_locomotives(file.as_bytes(), NAMES_FILE.as_bytes(), &[new]);

    assert!(
        matches!(&result, Err(LocomotiveEditError::ChangesModel(model)) if model == "GP7"),
        "{result:?}"
    );
}

#[test]
fn a_value_that_would_change_the_model_in_the_file_is_refused() {
    let new = bare("14", "GP7");

    for new in [
        NewLocomotive {
            common: RollingStock {
                type_name: "Electric".to_owned(),
                ..new.common.clone()
            },
            ..new.clone()
        },
        NewLocomotive {
            common: RollingStock {
                length: Some(57),
                ..new.common.clone()
            },
            ..new.clone()
        },
        NewLocomotive {
            horsepower: Some(1750),
            ..new.clone()
        },
        NewLocomotive {
            weight_tons: Some(121),
            ..new.clone()
        },
        NewLocomotive {
            b_unit: Some(true),
            ..new.clone()
        },
    ] {
        assert_changes_gp7(ENGINE_FILE, new);
    }
}

#[test]
fn a_value_for_a_model_that_has_an_empty_value_or_none_is_refused() {
    let stronger = NewLocomotive {
        horsepower: Some(1500),
        ..bare("14", "GP7")
    };

    for unknown in ["", " hp=\"\""] {
        let file = ENGINE_FILE
            .replace(" hp=\"900\"", unknown)
            .replace(" hp=\"1500\"", unknown);

        assert_changes_gp7(&file, stronger.clone());
    }
}

#[test]
fn if_locomotives_of_a_model_disagree_only_the_last_value_is_accepted() {
    // A clone counts too. JMRI reads it after the others.
    let file = ENGINE_FILE.replace(
        "  </engines>",
        "    <engine id=\"PHW12-(Clone)0001\" roadName=\"PHW\" roadNumber=\"12-(Clone)0001\" model=\"GP7\" hp=\"1\" clone=\"true\" />\n  </engines>",
    );
    let with_horsepower = |horsepower| NewLocomotive {
        horsepower: Some(horsepower),
        ..bare("14", "GP7")
    };

    assert_changes_gp7(&file, with_horsepower(900));
    assert_changes_gp7(&file, with_horsepower(1500));

    let files = add_locomotives(
        file.as_bytes(),
        NAMES_FILE.as_bytes(),
        &[with_horsepower(1)],
    )
    .unwrap();

    assert!(line(&files, "PHW14").contains("hp=\"1\""));

    for engine in file.lines().filter(|line| line.contains("<engine ")) {
        assert_eq!(files.engine_file.matches(engine).count(), 1, "{engine}");
    }
}

#[test]
fn a_value_that_one_new_locomotive_gives_reaches_the_others_of_its_model() {
    let long = NewLocomotive {
        common: RollingStock {
            length: Some(71),
            ..bare("15", "GG1").common
        },
        ..bare("15", "GG1")
    };

    let files = added(&[bare("14", "GG1"), long]).unwrap();

    assert!(line(&files, "PHW14").contains("length=\"71\""));
    assert!(line(&files, "PHW15").contains("length=\"71\""));
}

#[test]
fn two_new_locomotives_that_disagree_about_their_model_are_refused() {
    let first = NewLocomotive {
        horsepower: Some(1),
        ..bare("14", "GG1")
    };
    let second = NewLocomotive {
        horsepower: Some(2),
        ..bare("15", "GG1")
    };

    let error = added(&[first, second]).unwrap_err();

    assert!(matches!(&error, LocomotiveEditError::ModelDisagrees(model) if model == "GG1"));
}

#[test]
fn unknown_values_of_a_new_model_are_left_out() {
    let files = added(&[bare("14", "GG1")]).unwrap();

    // JMRI has its own values for some models. If the file leaves out one of
    // these values, JMRI uses its own.
    assert_eq!(
        line(&files, "PHW14"),
        r#"<engine id="PHW14" roadName="PHW" roadNumber="14" moves="0" date="" selected="false" owner="Lee" model="GG1" />"#
    );
}

#[test]
fn a_locomotive_with_no_model_is_written_as_jmri_writes_it() {
    let files = added(&[bare("14", "")]).unwrap();

    assert_eq!(
        line(&files, "PHW14"),
        r#"<engine id="PHW14" roadName="PHW" roadNumber="14" type="" length="0" moves="0" date="" selected="false" owner="Lee" model="" hp="" bUnit="false" />"#
    );
    assert!(!files.engine_file.contains("<model name=\"\""));
}

#[test]
fn a_locomotive_with_no_model_cannot_have_values_that_jmri_would_drop() {
    let horsepower = NewLocomotive {
        horsepower: Some(0),
        ..bare("14", "")
    };
    let weight = NewLocomotive {
        weight_tons: Some(100),
        ..bare("14", "")
    };
    let b_unit = NewLocomotive {
        b_unit: Some(true),
        ..bare("14", "")
    };

    for locomotive in [horsepower, weight, b_unit] {
        let error = added(&[locomotive]).unwrap_err();

        assert!(matches!(&error, LocomotiveEditError::NeedsModel(id) if id == "PHW14"));
    }
}

#[test]
fn an_id_already_in_use_is_refused() {
    let same_twice = [bare("14", "GP7"), bare("14", "GP7")];

    for locomotives in [&[bare("10", "GP7")][..], &same_twice] {
        let result = added(locomotives);

        assert!(matches!(result, Err(LocomotiveEditError::IdInUse(_))));
    }
}

#[test]
fn a_file_without_a_list_is_refused() {
    for list in ["models", "types", "lengths", "engines"] {
        let file = ENGINE_FILE
            .replace(&format!("<{list}"), "<other")
            .replace(&format!("</{list}>"), "</other>");
        let new = NewLocomotive {
            common: RollingStock {
                type_name: "Diesel".to_owned(),
                length: Some(1),
                ..bare("14", "GG1").common
            },
            ..bare("14", "GG1")
        };
        let result = add_locomotives(file.as_bytes(), NAMES_FILE.as_bytes(), &[new]);

        assert!(
            matches!(result, Err(LocomotiveEditError::File(_))),
            "{list}"
        );
    }

    let names = NAMES_FILE.replace("<colors />", "");
    let painted = NewLocomotive {
        common: RollingStock {
            color: "Red".to_owned(),
            ..bare("14", "GP7").common
        },
        ..bare("14", "GP7")
    };
    let error = add_locomotives(ENGINE_FILE.as_bytes(), names.as_bytes(), &[painted]).unwrap_err();

    assert_eq!(
        error.to_string(),
        "OperationsCarRoster.xml has no colors element"
    );
}

#[test]
fn a_character_that_xml_does_not_allow_is_refused() {
    let new = NewLocomotive {
        common: RollingStock {
            comment: "\u{1}".to_owned(),
            ..bare("14", "GP7").common
        },
        ..bare("14", "GP7")
    };

    let result = added(&[new]);

    assert!(matches!(
        result,
        Err(LocomotiveEditError::Edit(EditError::NotXml(_)))
    ));
}

#[test]
fn each_error_says_what_is_wrong() {
    let taken = added(&[bare("10", "GP7")]).unwrap_err();
    let no_model = added(&[NewLocomotive {
        b_unit: Some(true),
        ..bare("14", "")
    }])
    .unwrap_err();
    let disagrees = added(&[
        NewLocomotive {
            weight_tons: Some(1),
            ..bare("14", "GG1")
        },
        NewLocomotive {
            weight_tons: Some(2),
            ..bare("15", "GG1")
        },
    ])
    .unwrap_err();
    let changes = added(&[NewLocomotive {
        weight_tons: Some(1),
        ..bare("14", "GP7")
    }])
    .unwrap_err();

    assert_eq!(
        taken.to_string(),
        "another locomotive already has the ID \"PHW10\""
    );
    assert_eq!(
        no_model.to_string(),
        "give the locomotive \"PHW14\" a model, or clear its horsepower, weight, and B-unit setting"
    );
    assert_eq!(
        disagrees.to_string(),
        "the new locomotives of the model \"GG1\" need the same model settings"
    );
    assert_eq!(
        changes.to_string(),
        "if the model \"GP7\" gets the new values, its locomotives in the file change too"
    );
}

#[test]
fn adding_no_locomotives_leaves_saved_files_as_they_were() {
    let engines = include_bytes!("layouts/sample.jmri/operations/OperationsEngineRoster.xml");
    let cars = include_bytes!("layouts/sample.jmri/operations/OperationsCarRoster.xml");

    let files = add_locomotives(engines, cars, &[]).unwrap();

    assert_eq!(files.engine_file.as_bytes(), engines);
    assert_eq!(files.car_file.as_bytes(), cars);
}

#[test]
fn a_new_locomotive_with_an_unknown_location_is_marked() {
    let mut new = bare("14", "GP7");
    new.common.location_unknown = true;
    new.common.out_of_service = true;

    let files = added(&[new]).unwrap();

    assert!(line(&files, "PHW14").contains(r#"owner="Lee" locUnknown="true" outOfService="true""#));
}
