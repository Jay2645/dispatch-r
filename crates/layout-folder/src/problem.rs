//! A value in one entry that could not be read, reported while the rest of the file is read.
//!
//! A layout with one bad value in one car is still a layout: the car keeps what could be read
//! and the problem is listed beside it, for the caller to show.

use crate::document::ElementId;
use crate::error::Error;

/// Something wrong inside one element of a file, found while reading it. The entry is still
/// read: the value that was wrong is left out (none, false or empty) and everything else in
/// the file is read as usual.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The element it was found in: a car, a track, a locomotive, a function label.
    pub element: ElementId,
    /// What is wrong, naming the file, the element and the attribute.
    pub error: Error,
}

/// The problems found so far while reading one file.
#[derive(Debug, Default)]
pub(crate) struct Problems(Vec<Problem>);

impl Problems {
    /// The value of `result`, or its type's empty value when it failed, in which case the
    /// failure is listed against `element`.
    pub(crate) fn keep<T: Default>(&mut self, element: ElementId, result: Result<T, Error>) -> T {
        result.unwrap_or_else(|error| {
            self.0.push(Problem { element, error });
            T::default()
        })
    }

    /// Lists a problem that has no value to stand in for.
    pub(crate) fn report(&mut self, element: ElementId, error: Error) {
        self.0.push(Problem { element, error });
    }

    pub(crate) fn into_vec(self) -> Vec<Problem> {
        self.0
    }
}
