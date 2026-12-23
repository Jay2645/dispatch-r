//! Describes a piece of track and the routes that a train can take through it.

use serde::Deserialize;

use crate::plan::{EndpointId, SectionId};

/// The number that a file gives to a [`Part`]. The number can change each time
/// the plan is exported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
pub struct PartId(pub i64);

/// A piece of track.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(from = "PartInFile")]
pub struct Part {
    /// The number of this piece.
    pub id: PartId,
    /// An ID that stays the same each time the plan is exported.
    pub guid: Option<String>,
    /// The type of track.
    pub part_type: PartType,
    /// The label that someone gave the piece.
    pub label: Option<String>,
    /// Whether the track is on a bridge.
    pub on_bridge: bool,
    /// Whether the track is in a tunnel or under the layout.
    pub hidden: bool,
    /// The ends of the piece.
    pub endpoints: Vec<EndpointId>,
    /// The routes through the piece.
    pub routes: Vec<Route>,
    /// The ways that a train can go through the switches in the piece.
    pub switchpoints: Vec<Switchpoint>,
    /// The places where one route crosses another at the same level.
    pub crossingpoints: Vec<Crossingpoint>,
}

/// The type of a piece of track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PartType {
    /// Straight track.
    Straight,
    /// Curved track.
    Curve,
    /// Flexible track.
    Flex,
    /// A switch with a leg that turns off to the left.
    #[serde(rename = "turnout-left")]
    TurnoutLeft,
    /// A switch with a leg that turns off to the right.
    #[serde(rename = "turnout-right")]
    TurnoutRight,
    /// A wye. Some files also use this type for left and right switches.
    Turnout,
    /// A three-way switch.
    ThreeWay,
    /// A four-way switch.
    FourWay,
    /// A place where tracks cross at the same level.
    Crossing,
    /// A crossing that also lets a train change from one track to the other.
    SlipSwitch,
    /// Switches that connect one track to the track beside it.
    Crossover,
    /// A bumper at the end of a track.
    Buffer,
    /// Short pieces of track.
    Stubs,
    /// A bridge that turns to line up with one track at a time.
    Turntable,
    /// A bridge that slides sideways to line up with one track at a time.
    TransferTable,
    /// Any other type of track.
    #[serde(other)]
    Unknown,
}

/// A path from one end of a piece of track to another.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Route {
    /// The end where the route starts.
    pub from: EndpointId,
    /// The end where the route stops.
    pub to: EndpointId,
    /// Which way a train may go.
    pub direction_of_travel: Travel,
    /// The length of the route.
    pub length: f64,
    /// The electrical section that the route is in.
    pub section: Option<SectionId>,
}

/// Which way a train may go along a [`Route`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Travel {
    /// Only from the start to the end.
    Forth,
    /// Only from the end to the start.
    Back,
    /// Either way.
    Both,
}

/// A way for a train to go through a switch.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Switchpoint {
    /// The end where the train enters.
    pub from: EndpointId,
    /// The end where the train leaves.
    pub to: EndpointId,
    /// The leg of the switch that the train takes.
    pub leg: Leg,
}

/// A place where one route crosses another at the same level.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Crossingpoint {
    /// The end where the first route starts.
    pub from1: EndpointId,
    /// The end where the first route stops.
    pub to1: EndpointId,
    /// The end where the second route starts.
    pub from2: EndpointId,
    /// The end where the second route stops.
    pub to2: EndpointId,
}

/// A leg of a switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum Leg {
    /// The leg that a train takes when the switch is set to normal.
    #[serde(rename = "N")]
    Normal,
    /// The leg that turns left.
    #[serde(rename = "L")]
    Left,
    /// The leg that turns right.
    #[serde(rename = "R")]
    Right,
    /// Some switches have two legs on the left. This leg is the outer one.
    #[serde(rename = "LL")]
    FarLeft,
    /// Some switches have two legs on the right. This leg is the outer one.
    #[serde(rename = "RR")]
    FarRight,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct PartInFile {
    attributes: PartAttributes,
    endpoint_ids: Vec<EndpointId>,
    routes: Vec<Route>,
    #[serde(default)]
    switchpoints: Vec<Switchpoint>,
    #[serde(default)]
    crossingpoints: Vec<Crossingpoint>,
}

#[derive(Deserialize)]
struct PartAttributes {
    id: PartId,
    guid: Option<String>,
    #[serde(rename = "type")]
    part_type: PartType,
    label: Option<String>,
    bridge: bool,
    hidden: bool,
}

impl From<PartInFile> for Part {
    fn from(part: PartInFile) -> Self {
        Part {
            id: part.attributes.id,
            guid: part.attributes.guid,
            part_type: part.attributes.part_type,
            label: part.attributes.label,
            on_bridge: part.attributes.bridge,
            hidden: part.attributes.hidden,
            endpoints: part.endpoint_ids,
            routes: part.routes,
            switchpoints: part.switchpoints,
            crossingpoints: part.crossingpoints,
        }
    }
}
