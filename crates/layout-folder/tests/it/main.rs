//! Tests of the `layout-folder` crate, in one program so that the made-up files are shared.

#![expect(
    clippy::expect_used,
    reason = "a helper in a test that cannot continue fails the test by panicking, as a test does"
)]

mod cars;
mod document;
mod engines;
mod error;
mod fixtures;
mod folder;
mod places;
mod props;
mod roster;
mod snapshots;
mod splice;
mod support;
