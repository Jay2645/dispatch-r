//! Searches a list with a few typed words. Also finds other names, such as
//! "Santa Fe" for "ATSF". The caller gives the crate the list and the names.

mod other_names;
mod search_list;
mod words;

pub use other_names::OtherNames;
pub use search_list::SearchList;
pub use words::words;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExample;
