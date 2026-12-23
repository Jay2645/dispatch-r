//! Finds the other names of a railroad, a town, or a track. For example, it
//! finds "Santa Fe" for "ATSF". The caller gives the crate all the names.

mod other_names;
mod words;

pub use other_names::OtherNames;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExample;
