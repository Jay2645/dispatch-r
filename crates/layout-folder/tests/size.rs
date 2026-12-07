//! A layout of the largest size the project aims at (ARCH-8) is read within a stated time and
//! memory budget.
//!
//! The files are made up here, in memory: 13,000 cars with about thirty attributes each,
//! 5,000 Operations locomotives and 400 locations with three tracks each. This is its own
//! test program, so that the peak memory it reports is this test's alone.
//!
//! Budget: reading and viewing all the files takes under 5 seconds, and the program's peak
//! memory stays under 150 MB, in an unoptimized test build. It measured about 1 second and
//! 40 MB on a machine with 2 CPUs and 6 GB of memory when the budget was set.

#![expect(
    clippy::expect_used,
    reason = "a helper in a test that cannot continue fails the test by panicking, as a test does"
)]

use std::fmt::Write as _;
use std::fs;
use std::time::{Duration, Instant};

use layout_folder::{Cars, Document, Engines, Places};

const CARS: usize = 13_000;
const ENGINES: usize = 5_000;
const LOCATIONS: usize = 400;
const TIME_BUDGET: Duration = Duration::from_secs(5);
const MEMORY_BUDGET_KB: u64 = 150 * 1024;

const HEAD: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
<?xml-stylesheet type=\"text/xsl\" href=\"../xml/XSLT/x.xsl\"?>\n\
<!DOCTYPE operations-config SYSTEM \"../xml/DTD/x.dtd\">\n<operations-config>\n";

fn parse(name: &str, text: &str) -> Document {
    Document::parse(name, text.as_bytes().to_vec()).expect("the made-up file is well-formed")
}

fn locations() -> String {
    let mut text = format!("{HEAD}  <locations>\n");
    for location in 0..LOCATIONS {
        let _ = writeln!(
            text,
            "    <location id=\"{location}\" name=\"Shelf {location}\" comment=\"&lt;b&gt;box&lt;/b&gt;\" ops=\"0\" dir=\"15\">"
        );
        for track in 0..3 {
            let _ = writeln!(
                text,
                "      <track id=\"{location}s{track}\" name=\"Box {track}\" trackType=\"Spur\" length=\"100\" moves=\"0\"><types><carType name=\"Boxcar\"/></types></track>"
            );
        }
        text.push_str("    </location>\n");
    }
    text.push_str("  </locations>\n</operations-config>\n");
    text
}

fn cars() -> String {
    let mut text = format!("{HEAD}  <cars>\n");
    for car in 0..CARS {
        let (location, track) = (car % LOCATIONS, car % 3);
        let _ = writeln!(
            text,
            "    <car id=\"R{car}\" roadName=\"R\" roadNumber=\"{car}\" type=\"Boxcar\" length=\"40\" color=\"Red\" \
weight=\"4.5\" weightTons=\"30\" built=\"1952\" owner=\"Me\" comment=\"made up car {car}\" \
locationId=\"{location}\" secLocationId=\"{location}s{track}\" load=\"E\" kernel=\"\" blocking=\"0\" \
passenger=\"false\" caboose=\"false\" fred=\"false\" moves=\"0\" date=\"2024-01-01\" selected=\"false\" \
value=\"\" rfid=\"\" lastLocationId=\"1\" lastTrackId=\"1s1\" pickupTime=\"\" setoutTime=\"\" />"
        );
    }
    text.push_str("  </cars>\n</operations-config>\n");
    text
}

fn engines() -> String {
    let mut text = format!("{HEAD}  <engines>\n");
    for engine in 0..ENGINES {
        let _ = writeln!(
            text,
            "    <engine id=\"E{engine}\" roadName=\"E\" roadNumber=\"{engine}\" model=\"M{}\" type=\"Diesel\" \
length=\"55\" hp=\"2000\" weightTons=\"120\" bUnit=\"false\" owner=\"Me\" comment=\"\" \
locationId=\"{}\" secLocationId=\"{}s0\" />",
            engine % 60,
            engine % LOCATIONS,
            engine % LOCATIONS
        );
    }
    text.push_str("  </engines>\n</operations-config>\n");
    text
}

/// The peak resident memory of this program so far, in kilobytes, where the system says.
fn peak_memory_kb() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with("VmHWM:"))?;
    line.split_whitespace().nth(1)?.parse().ok()
}

#[test]
fn a_large_layout_is_read_within_the_stated_time_and_memory() {
    let settings = format!(
        "{HEAD}  <operations><settings lengthUnit=\"Feet\" scale=\"6\"/></operations>\n</operations-config>\n"
    );
    let (locations, cars, engines) = (locations(), cars(), engines());

    let started = Instant::now();
    let places = Places::from_documents(
        &parse("OperationsLocationRoster.xml", &locations),
        &parse("Operations.xml", &settings),
    )
    .expect("places");
    let cars = Cars::from_document(&parse("OperationsCarRoster.xml", &cars)).expect("cars");
    let engines =
        Engines::from_document(&parse("OperationsEngineRoster.xml", &engines)).expect("engines");
    let took = started.elapsed();

    assert_eq!(places.locations.len(), LOCATIONS);
    assert_eq!(cars.items().len(), CARS);
    assert_eq!(engines.items().len(), ENGINES);
    assert!(places.problems.is_empty() && cars.problems.is_empty() && engines.problems.is_empty());
    assert!(
        took < TIME_BUDGET,
        "reading took {took:?}, budget {TIME_BUDGET:?}"
    );
    if let Some(peak) = peak_memory_kb() {
        assert!(
            peak < MEMORY_BUDGET_KB,
            "peak memory {peak} kB, budget {MEMORY_BUDGET_KB} kB"
        );
    }
}
