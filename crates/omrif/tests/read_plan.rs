//! Tests for reading a track plan. The plan in `plans/siding.omrif` is made up.
//! The expected values come from the description of each field at
//! <https://www.omrif.com/spec/>.

use std::error::Error;

use omrif::{Endpoint, EndpointId, Plan, PlanError, Point, Section, SectionId, Unit, read_plan};

const SIDING: &str = include_str!("plans/siding.omrif");

fn read_changed(old: &str, new: &str) -> Result<Plan, PlanError> {
    assert_eq!(
        SIDING.matches(old).count(),
        1,
        "the plan should have {old} once"
    );
    read_plan(SIDING.replace(old, new).as_bytes())
}

#[test]
fn a_plan_has_its_work_area_joins_and_sections() {
    let plan = read_plan(SIDING.as_bytes()).unwrap();
    assert_eq!(plan.unit, Unit::Inch);
    assert_eq!([plan.length, plan.width], [48.0, 12.0]);
    assert_eq!(plan.connections, [[EndpointId(1), EndpointId(3)]]);
    let main = Section {
        id: SectionId(0),
        name: "Main".to_owned(),
        length: 12.25,
    };
    assert_eq!(plan.sections, [main]);
}

#[test]
fn an_end_with_no_height_is_at_height_zero() {
    let plan = read_plan(SIDING.as_bytes()).unwrap();
    let raised = Endpoint {
        id: EndpointId(0),
        position: Point {
            x: 2.0,
            y: 6.0,
            z: 1.5,
        },
        direction: 90.0,
    };
    let flat = Endpoint {
        id: EndpointId(1),
        position: Point {
            x: 8.0,
            y: 6.0,
            z: 0.0,
        },
        direction: 270.0,
    };
    assert_eq!(plan.endpoints[..2], [raised, flat]);
}

#[test]
fn every_unit_in_the_format_is_read() {
    let units = [
        ("mm", Unit::Millimeter),
        ("cm", Unit::Centimeter),
        ("m", Unit::Meter),
        ("foot", Unit::Foot),
    ];

    for (name, unit) in units {
        let plan = read_changed("\"inch\"", &format!("\"{name}\"")).unwrap();
        assert_eq!(plan.unit, unit, "{name}");
    }
}

#[test]
fn a_later_version_1_and_a_plan_with_no_version_are_read() {
    let plan = read_plan(SIDING.as_bytes()).unwrap();
    assert_eq!(read_changed("\"1.0\"", "\"1.7\"").unwrap(), plan);
    assert_eq!(read_changed("\"version\": \"1.0\",", "").unwrap(), plan);
}

#[test]
fn another_version_is_refused_before_the_rest_is_read() {
    let error = read_plan(br#"{ "version": "2.0", "tracks": [] }"#).unwrap_err();
    assert_eq!(error.to_string(), "OMRIF version 2.0 is not supported");
    assert!(read_changed("\"1.0\"", "\"10.0\"").is_err());
}

#[test]
fn a_mistake_is_reported_with_its_line() {
    let error = read_changed("[20, 6]", "[20]").unwrap_err();
    let cause = "a point needs two or three numbers at line 11 column 30";
    assert_eq!(error.source().unwrap().to_string(), cause);
    assert_eq!(
        error.to_string(),
        format!("the file is not an OMRIF plan: {cause}")
    );
}

#[test]
fn a_file_that_was_cut_short_is_refused() {
    let whole = SIDING.trim_end();

    for end in 0..whole.len() {
        assert!(read_plan(&whole.as_bytes()[..end]).is_err(), "cut at {end}");
    }
}
