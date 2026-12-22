//! Checks how much work the readers do on the large railroad in
//! `tests/layouts/mega.jmri`. [Gungraun](https://github.com/gungraun/gungraun)
//! counts the processor instructions that each reader needs. The count hardly
//! changes between runs, even on a slow or busy computer.
#![expect(
    missing_docs,
    reason = "Gungraun's macros make public items without doc comments"
)]

use gungraun::prelude::*;
use gungraun::{Callgrind, EventKind};
use model_railroad_records::{
    Car, Location, Locomotive, RecordFileError, RollingStockList, RosterEntry, read_cars,
    read_locations, read_locomotives, read_roster,
};

const LOCATIONS: &[u8] =
    include_bytes!("../tests/layouts/mega.jmri/operations/OperationsLocationRoster.xml");
const CARS: &[u8] = include_bytes!("../tests/layouts/mega.jmri/operations/OperationsCarRoster.xml");
const LOCOMOTIVES: &[u8] =
    include_bytes!("../tests/layouts/mega.jmri/operations/OperationsEngineRoster.xml");
const ROSTER: &[u8] = include_bytes!("../tests/layouts/mega.jmri/roster.xml");

/// The benchmark fails if a reader uses more instructions than this limit. The
/// count changes a little with each version of the compiler, so the limits
/// below leave about 25% to spare.
fn at_most(million_instructions: u64) -> LibraryBenchmarkConfig {
    let mut callgrind = Callgrind::default();
    callgrind.hard_limits([(EventKind::Ir, million_instructions * 1_000_000)]);
    let mut config = LibraryBenchmarkConfig::default();
    config.tool(callgrind);
    config
}

#[library_benchmark(config = at_most(560))]
fn cars() -> Result<RollingStockList<Car>, RecordFileError> {
    read_cars(CARS)
}

#[library_benchmark(config = at_most(200))]
fn locomotives() -> Result<RollingStockList<Locomotive>, RecordFileError> {
    read_locomotives(LOCOMOTIVES)
}

#[library_benchmark(config = at_most(50))]
fn locations() -> Result<Vec<Location>, RecordFileError> {
    read_locations(LOCATIONS)
}

#[library_benchmark(config = at_most(410))]
fn roster() -> Result<Vec<RosterEntry>, RecordFileError> {
    read_roster(ROSTER)
}

library_benchmark_group!(name = readers; benchmarks = cars, locomotives, locations, roster);
main!(library_benchmark_groups = readers);
