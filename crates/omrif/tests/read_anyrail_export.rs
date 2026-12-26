//! Tests for reading a plan that [AnyRail](https://www.anyrail.com/) 7.25.0
//! exported. The plan was drawn for these tests and has 14 types of track. The
//! expected values were copied from AnyRail's screens before anyone opened the
//! export. AnyRail showed them in inches and feet, and exported the plan in
//! centimeters.

use std::collections::HashMap;

use omrif::{
    EndpointId, Leg, Part, PartType, Plan, PlanError, Route, Section, Travel, Unit, read_plan,
};

const INCH: f64 = 2.54;
const FOOT: f64 = 12.0 * INCH;

fn anyrail_plan() -> Result<Plan, PlanError> {
    read_plan(include_bytes!("plans/anyrail.omrif"))
}

/// AnyRail rounds every number to two decimals on its screens and in the
/// export.
fn assert_close(exported: f64, shown: f64, unit: f64) {
    let difference = (exported / unit - shown).abs();
    assert!(
        difference < 0.011,
        "AnyRail showed {shown}, but the export has {exported} cm"
    );
}

fn first(plan: &Plan, part_type: PartType) -> Option<&Part> {
    plan.parts
        .iter()
        .find(|part| part.attributes.part_type == part_type)
}

fn types_at(plan: &Plan, ends: [EndpointId; 2]) -> Vec<PartType> {
    plan.parts
        .iter()
        .filter(|part| ends.iter().any(|end| part.endpoints.contains(end)))
        .map(|part| part.attributes.part_type)
        .collect()
}

fn types_in(plan: &Plan, section: &Section) -> Vec<PartType> {
    let in_section = |route: &Route| route.section == Some(section.id);
    plan.parts
        .iter()
        .filter(|part| part.routes.iter().any(in_section))
        .map(|part| part.attributes.part_type)
        .collect()
}

fn sorted_names(types: impl IntoIterator<Item = PartType>) -> Vec<String> {
    let mut names: Vec<_> = types
        .into_iter()
        .map(|part_type| format!("{part_type:?}"))
        .collect();
    names.sort();
    names
}

#[test]
fn the_work_area_is_72_by_54_inches() {
    let plan = anyrail_plan().unwrap();
    assert_eq!(plan.work_area.unit, Unit::Centimeter);
    assert_close(plan.work_area.length, 72.0, INCH);
    assert_close(plan.work_area.width, 54.0, INCH);
}

#[test]
fn every_piece_has_the_type_drawn() {
    let mut counts = HashMap::new();

    for part in anyrail_plan().unwrap().parts {
        *counts.entry(part.attributes.part_type).or_insert(0) += 1;
    }

    let drawn = HashMap::from([
        (PartType::Straight, 9),
        (PartType::Curve, 1),
        (PartType::Flex, 1),
        (PartType::TurnoutRight, 1),
        (PartType::TurnoutLeft, 1),
        (PartType::Turnout, 1),
        (PartType::ThreeWay, 1),
        (PartType::FourWay, 1),
        (PartType::Crossing, 1),
        (PartType::SlipSwitch, 1),
        (PartType::Crossover, 1),
        (PartType::Buffer, 1),
        (PartType::Turntable, 1),
        (PartType::TransferTable, 1),
    ]);
    assert_eq!(counts, drawn);
}

#[test]
fn every_joint_is_between_the_pieces_drawn_there() {
    use PartType::*;
    let plan = anyrail_plan().unwrap();
    let mut joints: Vec<_> = plan
        .connections
        .iter()
        .map(|ends| sorted_names(types_at(&plan, *ends)))
        .collect();
    let mut drawn = [
        [Straight, TurnoutRight],
        [TurnoutRight, Straight],
        [Straight, Straight],
        [Straight, SlipSwitch],
        [TurnoutRight, TurnoutLeft],
        [TurnoutLeft, Buffer],
        [Straight, TransferTable],
        [Straight, TransferTable],
        [Straight, Flex],
        [Turntable, Straight],
        [Turntable, Straight],
        [Straight, Crossing],
        [Crossing, ThreeWay],
        [Crossing, Straight],
        [ThreeWay, Turnout],
        [ThreeWay, Curve],
        [Crossover, FourWay],
    ]
    .map(sorted_names);
    joints.sort();
    drawn.sort();
    assert_eq!(joints, drawn);
}

// AnyRail's screen shows the bumper in the Main section. The export does not
// name a section for the bumper.
#[test]
fn each_section_has_its_name_length_and_pieces() {
    use PartType::*;
    let plan = anyrail_plan().unwrap();
    let names: Vec<_> = plan.sections.iter().map(|section| &section.name).collect();
    assert_eq!(names, ["Main", "Yard"]);
    assert_close(plan.sections[0].length, 7.33, FOOT);
    assert_close(plan.sections[1].length, 5.87, FOOT);

    let main = types_in(&plan, &plan.sections[0]);
    let drawn_in_main = [
        Straight,
        TurnoutRight,
        Straight,
        Straight,
        SlipSwitch,
        TurnoutLeft,
    ];
    assert_eq!(sorted_names(main), sorted_names(drawn_in_main));

    let yard = types_in(&plan, &plan.sections[1]);
    let drawn_in_yard = [Straight, Crossing, ThreeWay, Turnout, Curve, Turntable];
    assert_eq!(sorted_names(yard), sorted_names(drawn_in_yard));
}

#[test]
fn only_one_track_of_the_crossing_is_in_a_section() {
    let plan = anyrail_plan().unwrap();
    let crossing = first(&plan, PartType::Crossing).unwrap();
    let sections = crossing.routes.iter().filter_map(|route| route.section);
    assert_eq!(sections.count(), 1);
}

#[test]
fn a_setting_is_only_on_the_piece_that_has_it() {
    let plan = anyrail_plan().unwrap();
    let labels: Vec<_> = plan
        .parts
        .iter()
        .filter_map(|part| part.attributes.label.as_ref())
        .collect();
    assert_eq!(labels, ["Test switch"]);
    assert!(
        first(&plan, PartType::TurnoutRight)
            .unwrap()
            .attributes
            .label
            .is_some()
    );

    let bridges: Vec<_> = plan
        .parts
        .iter()
        .filter(|part| part.attributes.on_bridge)
        .collect();
    assert_eq!(bridges.len(), 1);
    assert_eq!(bridges[0].attributes.part_type, PartType::Straight);

    let hidden: Vec<_> = plan
        .parts
        .iter()
        .filter(|part| part.attributes.hidden)
        .collect();
    assert_eq!(hidden, [first(&plan, PartType::Flex).unwrap()]);

    let raised: Vec<_> = plan
        .endpoints
        .iter()
        .filter(|end| end.position.z != 0.0)
        .collect();
    assert_eq!(raised.len(), 1);
    assert_close(raised[0].position.z, 0.5, INCH);
}

#[test]
fn the_one_way_track_leads_away_from_the_transfer_table() {
    let plan = anyrail_plan().unwrap();
    let routes = plan.parts.iter().flat_map(|part| &part.routes);
    let one_way: Vec<_> = routes
        .filter(|route| route.direction_of_travel != Travel::Both)
        .collect();
    assert_eq!(one_way.len(), 1);
    assert_eq!(one_way[0].direction_of_travel, Travel::Back);

    let joint = plan
        .connections
        .iter()
        .find(|ends| ends.contains(&one_way[0].to))
        .unwrap();
    assert!(types_at(&plan, *joint).contains(&PartType::TransferTable));
}

#[test]
fn the_flex_track_is_as_long_as_it_was_drawn() {
    let plan = anyrail_plan().unwrap();
    assert_close(
        first(&plan, PartType::Flex).unwrap().routes[0].length,
        33.36,
        INCH,
    );
}

#[test]
fn each_switch_has_the_legs_of_its_type() {
    let plan = anyrail_plan().unwrap();

    for (part_type, legs) in [
        (PartType::TurnoutRight, vec![Leg::Normal, Leg::Right]),
        (PartType::TurnoutLeft, vec![Leg::Normal, Leg::Left]),
        (PartType::Turnout, vec![Leg::Left, Leg::Right]),
        (PartType::ThreeWay, vec![Leg::Normal, Leg::Left, Leg::Right]),
    ] {
        let switchpoints = &first(&plan, part_type).unwrap().switchpoints;
        assert_eq!(switchpoints.len(), legs.len(), "{part_type:?}");

        for leg in legs {
            assert!(
                switchpoints.iter().any(|choice| choice.leg == leg),
                "{part_type:?}"
            );
        }
    }
}
