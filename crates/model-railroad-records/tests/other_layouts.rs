//! Reads every railroad in the `other-layouts` folder of the repository, with
//! one test for each. If a railroad is not downloaded, its test is ignored. An
//! ordinary [Rust](https://www.rust-lang.org/) test has to be marked as ignored
//! before it is compiled, so we use
//! [libtest-mimic](https://github.com/LukasKalbertodt/libtest-mimic), which can
//! ignore a test when the tests run.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{fs, io};

use libtest_mimic::{Arguments, Failed, Trial};
use model_railroad_records::{
    RecordFileError, read_cars, read_locations, read_locomotives, read_roster,
};
use walkdir::WalkDir;

struct Reader {
    file_name: &'static str,
    /// The start of each XML element that the reader turns into a record.
    elements: &'static [&'static str],
    count_records: fn(&[u8]) -> Result<usize, RecordFileError>,
}

const READERS: [Reader; 4] = [
    Reader {
        file_name: "OperationsCarRoster.xml",
        elements: &["<car id="],
        count_records: |xml| read_cars(xml).map(|cars| cars.entries.len() + cars.duplicates.len()),
    },
    Reader {
        file_name: "OperationsEngineRoster.xml",
        elements: &["<engine id="],
        count_records: |xml| {
            read_locomotives(xml)
                .map(|locomotives| locomotives.entries.len() + locomotives.duplicates.len())
        },
    },
    Reader {
        file_name: "OperationsLocationRoster.xml",
        elements: &["<location id=", "<track id="],
        count_records: |xml| {
            read_locations(xml).map(|locations| {
                let tracks: usize = locations.iter().map(|town| town.tracks.len()).sum();
                locations.len() + tracks
            })
        },
    },
    Reader {
        file_name: "roster.xml",
        elements: &["<locomotive id="],
        count_records: |xml| read_roster(xml).map(|roster| roster.len()),
    },
];

fn main() -> io::Result<ExitCode> {
    let layouts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../other-layouts");
    let mut tests = Vec::new();

    for entry in fs::read_dir(layouts)? {
        let entry = entry?;

        if !entry.file_type()?.is_dir() {
            continue;
        }

        let name = entry.file_name().to_string_lossy().into_owned();
        tests.push(test_of(name, entry.path())?);
    }

    Ok(libtest_mimic::run(&Arguments::from_args(), tests).exit_code())
}

fn test_of(name: String, railroad: PathBuf) -> io::Result<Trial> {
    let is_missing = fs::read_dir(&railroad)?.next().is_none();
    let test = Trial::test(name, move || every_record_is_read(&railroad));

    if is_missing {
        return Ok(test.with_kind("not downloaded").with_ignored_flag(true));
    }

    Ok(test)
}

fn every_record_is_read(railroad: &Path) -> Result<(), Failed> {
    let mut files_read = 0;

    for entry in WalkDir::new(railroad) {
        let entry = entry?;
        let Some(reader) = READERS
            .iter()
            .find(|reader| entry.file_name() == reader.file_name)
        else {
            continue;
        };

        every_record_in_file_is_read(reader, entry.path())
            .map_err(|error| format!("{}: {error}", entry.path().display()))?;
        files_read += 1;
    }

    if files_read == 0 {
        return Err("there are no files to read. See other-layouts/README.md".into());
    }

    Ok(())
}

fn every_record_in_file_is_read(
    reader: &Reader,
    file: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let xml = fs::read_to_string(file)?;
    let elements: usize = reader
        .elements
        .iter()
        .map(|element| xml.matches(element).count())
        .sum();
    // The readers skip clones, which are temporary copies of a car or engine.
    let expected = elements - xml.matches("clone=\"true\"").count();
    let read = (reader.count_records)(xml.as_bytes())?;

    if read != expected {
        return Err(format!("read {read} of {expected} records").into());
    }

    Ok(())
}
