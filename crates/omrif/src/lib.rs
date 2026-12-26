//! Reads track plans in the [Open Model Railroad Interchange
//! Format](https://www.omrif.com/) (OMRIF). A plan lists the pieces of track.
//! Each end of a piece has a number and a position. If two pieces connect, the
//! plan gives the numbers of the ends that touch. The plan also divides the
//! track into electrical sections. Open the file in your program, then pass the
//! contents to [`read_plan`].

mod part;
mod plan;

pub use part::{
    Crossingpoint, Leg, Part, PartAttributes, PartId, PartType, Route, Switchpoint, Travel,
};
pub use plan::{
    Endpoint, EndpointId, Plan, PlanError, Point, Section, SectionId, Unit, WorkArea, read_plan,
};
