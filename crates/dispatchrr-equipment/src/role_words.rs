//! These words suggest a role when they are in the name of a location or track.
//! Write each one in lowercase. An entry can be a phrase, such as `bad order`.
//! TODO: Add words in other languages. Until then, a German storage location
//! called `Lager` can get the role `Layout` by mistake.

pub(crate) const STORAGE_WORDS: &[&str] = &[
    "storage", "shelf", "shelves", "box", "boxes", "tote", "totes", "drawer", "drawers", "cabinet",
    "cabinets", "tub", "tubs", "bin", "bins", "bag", "bags", "case", "cases",
];

pub(crate) const SHOP_WORDS: &[&str] = &[
    "shop",
    "shops",
    "repair",
    "repairs",
    "rip",
    "bad order",
    "bad orders",
    "workbench",
    "workbenches",
    "workshop",
    "workshops",
];

pub(crate) const FAULT_WORDS: &[&str] = &[
    "broken",
    "missing",
    "loose",
    "bent",
    "cracked",
    "damaged",
    "derails",
    "bad coupler",
];

pub(crate) const WORK_WORDS: &[&str] = &[
    "intake",
    "programming",
    "test",
    "testing",
    "paint",
    "painting",
    "decals",
    "weathering",
];

/// These words have no effect on the role. In `Basement shelf`, the role comes
/// from `shelf`.
pub(crate) const NEUTRAL_WORDS: &[&str] = &[
    "track", "tracks", "room", "basement", "garage", "attic", "closet", "my", "the", "left",
    "right", "top", "bottom", "go", "carry",
];
