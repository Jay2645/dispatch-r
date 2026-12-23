//! Reads track plans in the [Open Model Railroad Interchange
//! Format](https://www.omrif.com/) (OMRIF). Every piece of track in a plan has
//! endpoints. The plan gives the position of each endpoint and lists the pairs
//! that connect. It also divides the track into electrical sections. Open the
//! file in your program, then pass the contents to [`read_plan`].

mod part;
mod plan;

pub use part::{Crossingpoint, Leg, Part, PartId, PartType, Route, Switchpoint, Travel};
pub use plan::{Endpoint, EndpointId, Plan, PlanError, Point, Section, SectionId, Unit, read_plan};
