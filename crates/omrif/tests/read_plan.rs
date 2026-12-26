//! Tests for reading two made-up track plans. The expected values come from the
//! description of each field at <https://www.omrif.com/spec/>.

use std::error::Error;

use omrif::{
    Crossingpoint, Endpoint, EndpointId, Leg, Part, PartAttributes, PartId, PartType, Plan,
    PlanError, Point, Route, Section, SectionId, Switchpoint, Travel, Unit, read_plan,
};

const SIDING: &str = include_str!("plans/siding.omrif");
const CROSSOVER: &str = include_str!("plans/crossover.omrif");

fn read_changed(old: &str, new: &str) -> Result<Plan, PlanError> {
    assert_eq!(
        SIDING.matches(old).count(),
        1,
        "the plan should have {old} once"
    );
    read_plan(SIDING.replace(old, new).as_bytes())
}

fn route(from: u64, to: u64, direction_of_travel: Travel, length: f64) -> Route {
    Route {
        from: EndpointId(from),
        to: EndpointId(to),
        direction_of_travel,
        length,
        section: Some(SectionId(0)),
    }
}

#[test]
fn a_plan_has_its_work_area_joins_and_sections() {
    let plan = read_plan(SIDING.as_bytes()).unwrap();
    assert_eq!(plan.work_area.unit, Unit::Inch);
    assert_eq!([plan.work_area.length, plan.work_area.width], [48.0, 12.0]);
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
fn a_switch_has_its_label_routes_and_legs() {
    let plan = read_plan(SIDING.as_bytes()).unwrap();
    let leg = |to, leg| Switchpoint {
        from: EndpointId(0),
        to: EndpointId(to),
        leg,
    };
    let switch = Part {
        attributes: PartAttributes {
            id: PartId(10),
            guid: Some("00000000-0000-4000-8000-000000000001".to_owned()),
            part_type: PartType::TurnoutLeft,
            label: Some("East switch".to_owned()),
            on_bridge: false,
            hidden: false,
        },
        endpoints: vec![EndpointId(0), EndpointId(1), EndpointId(2)],
        routes: vec![
            route(0, 1, Travel::Both, 6.0),
            route(0, 2, Travel::Forth, 6.25),
        ],
        switchpoints: vec![leg(1, Leg::Normal), leg(2, Leg::Left)],
        crossingpoints: vec![],
    };
    assert_eq!(plan.parts[0], switch);
}

#[test]
fn a_piece_can_leave_out_everything_optional() {
    let plan = read_plan(SIDING.as_bytes()).unwrap();
    let flex = Part {
        attributes: PartAttributes {
            id: PartId(11),
            guid: None,
            part_type: PartType::Flex,
            label: None,
            on_bridge: true,
            hidden: true,
        },
        endpoints: vec![EndpointId(3), EndpointId(4)],
        routes: vec![Route {
            section: None,
            ..route(3, 4, Travel::Back, 12.0)
        }],
        switchpoints: vec![],
        crossingpoints: vec![],
    };
    assert_eq!(plan.parts[1], flex);
}

#[test]
fn a_crossover_has_a_choice_at_every_end_and_the_routes_that_cross() {
    let plan = read_plan(CROSSOVER.as_bytes()).unwrap();
    let crossover = &plan.parts[0];
    let choices_at = |end| -> Vec<(u64, Leg)> {
        crossover
            .switchpoints
            .iter()
            .filter(|choice| choice.from == EndpointId(end))
            .map(|choice| (choice.to.0, choice.leg))
            .collect()
    };
    assert_eq!(choices_at(0), [(1, Leg::Normal), (3, Leg::Right)]);
    assert_eq!(choices_at(1), [(0, Leg::Normal), (2, Leg::Left)]);
    assert_eq!(choices_at(2), [(3, Leg::Normal), (1, Leg::Left)]);
    assert_eq!(choices_at(3), [(2, Leg::Normal), (0, Leg::Right)]);

    let crossing = Crossingpoint {
        from1: EndpointId(0),
        to1: EndpointId(3),
        from2: EndpointId(2),
        to2: EndpointId(1),
    };
    assert_eq!(crossover.crossingpoints, [crossing]);
}

#[test]
fn every_part_type_and_leg_in_the_format_is_read() {
    let types = [
        ("straight", PartType::Straight),
        ("curve", PartType::Curve),
        ("turnout-right", PartType::TurnoutRight),
        ("turnout", PartType::Turnout),
        ("threeway", PartType::ThreeWay),
        ("fourway", PartType::FourWay),
        ("crossing", PartType::Crossing),
        ("slipswitch", PartType::SlipSwitch),
        ("crossover", PartType::Crossover),
        ("buffer", PartType::Buffer),
        ("stubs", PartType::Stubs),
        ("turntable", PartType::Turntable),
        ("transfertable", PartType::TransferTable),
        ("unknown", PartType::Unknown),
        ("a type added later", PartType::Unknown),
    ];

    for (name, part_type) in types {
        let plan = read_changed("\"flex\"", &format!("\"{name}\"")).unwrap();
        assert_eq!(plan.parts[1].attributes.part_type, part_type, "{name}");
    }

    for (name, leg) in [
        ("R", Leg::Right),
        ("LL", Leg::FarLeft),
        ("RR", Leg::FarRight),
    ] {
        let plan = read_changed("\"L\"", &format!("\"{name}\"")).unwrap();
        assert_eq!(plan.parts[0].switchpoints[1].leg, leg, "{name}");
    }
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
        assert_eq!(plan.work_area.unit, unit, "{name}");
    }
}

#[test]
fn a_plan_is_read_whatever_its_version() {
    let plan = read_plan(SIDING.as_bytes()).unwrap();

    for version in ["1.1", "2.0", "0.9"] {
        let read = read_changed("\"1.0\"", &format!("\"{version}\"")).unwrap();
        assert_eq!(read, plan, "{version}");
    }

    assert_eq!(read_changed("\"version\": \"1.0\",", "").unwrap(), plan);
}

#[test]
fn a_plan_that_cannot_be_read_names_its_unknown_version() {
    let error = read_plan(br#"{ "version": "2.0", "tracks": [] }"#).unwrap_err();
    assert_eq!(
        error.to_string(),
        "cannot read a plan from OMRIF version 2.0: missing field `layout` at line 1 column 34"
    );
    assert!(error.source().is_some());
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
