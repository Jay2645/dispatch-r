//! These tests read made-up [JMRI](https://www.jmri.org/) profiles from memory.
//! In some profiles, a file is missing, empty, or cut short.

mod common;

use std::cell::Cell;
use std::io;
use std::path::{Path, PathBuf};

use common::{LAYOUT, MemoryFiles};
use dispatchrr_equipment::{EquipmentResults, EquipmentStorage, LayoutFiles, ReadResult};
use dispatchrr_jmri_storage::{JmriStorage, JmriStorageError};
use jmri_records::RecordFileError;

const SETTINGS: &str = "profile/profile.properties";
const ON_SHELF: &str = "jmri-jmrit-roster.directory=profile:shelf";
const LOCATIONS: &str = "operations/OperationsLocationRoster.xml";
const CARS: &str = "operations/OperationsCarRoster.xml";
const LOCOMOTIVES: &str = "operations/OperationsEngineRoster.xml";
const ROSTER: &str = "shelf/roster.xml";

const FILES: [(&str, &str); 5] = [
    (SETTINGS, ON_SHELF),
    (
        LOCATIONS,
        r#"<operations-config><locations>
            <location id="1" name="Pine Hollow"><track id="1s1" name="Mill"/></location>
        </locations></operations-config>"#,
    ),
    (
        CARS,
        r#"<operations-config><cars>
            <car roadName="PHW" roadNumber="300" locationId="1" secLocationId="1s1"/>
            <car roadName="PHW" roadNumber="301" locationId="1"/>
            <car roadName="PHW" roadNumber="302" locationId="9" secLocationId="9s1"/>
            <car roadName="PHW" roadNumber="303" secLocationId="1s1"/>
            <car roadName="PHW" roadNumber="304" locationId="1" secLocationId="2s1"/>
        </cars></operations-config>"#,
    ),
    (
        LOCOMOTIVES,
        r#"<operations-config><engines>
            <engine roadName="PHW" roadNumber="10" locationId="1" secLocationId="1s1"/>
            <engine roadName="PHW" roadNumber="11" locationId="9"/>
        </engines></operations-config>"#,
    ),
    (
        ROSTER,
        r#"<roster-config><roster>
            <locomotive id="Old 10" roadName="PHW" roadNumber="10"/>
        </roster></roster-config>"#,
    ),
];

// Makes a test profile. `changed` is the name of one of its files, and `text`
// is what goes in that file. If `text` is `None`, the profile does not have
// that file.
fn profile_with(changed: &str, text: Option<&str>) -> MemoryFiles {
    let files = FILES.into_iter().filter_map(|(name, original)| {
        let text = if name == changed { text? } else { original };
        Some((name, text))
    });
    MemoryFiles::new(&files.collect::<Vec<_>>())
}

// Cuts a file off after its first record. A file can look like this while JMRI
// is still writing it.
fn cut_short(file: &str) -> String {
    let text = FILES.iter().find(|(name, _)| *name == file);
    let text = text.map_or("", |(_, text)| text);
    text.lines().take(2).collect::<Vec<_>>().join("\n")
}

fn read(files: &dyn LayoutFiles) -> EquipmentResults {
    JmriStorage::default().read(files)
}

// Returns the errors for the places, cars, locomotives, and DCC records, in
// that order.
fn reasons(results: EquipmentResults) -> [Option<String>; 4] {
    [
        results.places.err(),
        results.cars.err(),
        results.locomotives.err(),
        results.dcc.err(),
    ]
    .map(|reason| Some(reason?.to_string()))
}

// Each error message starts with a file's path. This function takes the file's
// name and returns that path.
fn shown(file: &str) -> String {
    let path: PathBuf = Path::new(LAYOUT).join(file).components().collect();
    path.display().to_string()
}

// A profile has four files of records: the locations, cars, locomotives, and
// roster. This function changes one file and reads the profile. It does this
// for each of the four files in turn. Each time, we expect an error that starts
// with the path of the changed file. We still expect the records from the other
// three files.
fn check_each_file(change: impl Fn(&str) -> MemoryFiles, expected: &str) {
    for (index, file) in [LOCATIONS, CARS, LOCOMOTIVES, ROSTER]
        .into_iter()
        .enumerate()
    {
        let results = read(&change(file));
        let has_records = [
            matches!(results.places, Ok(Some(_))),
            matches!(results.cars, Ok(Some(_))),
            matches!(results.locomotives, Ok(Some(_))),
            matches!(results.dcc, Ok(Some(_))),
        ];

        let reasons = reasons(results).into_iter().zip(has_records);

        for (other, (reason, has_records)) in reasons.enumerate() {
            let path = shown(file);
            let is_expected = reason
                .as_ref()
                .is_some_and(|reason| reason.starts_with(&path) && reason.contains(expected));
            assert_eq!(is_expected, other == index, "{file}: {reason:?}");
            assert_eq!(reason.is_some(), other == index, "{file}: {reason:?}");
            assert_eq!(has_records, other != index, "{file}");
        }
    }
}

#[test]
fn a_whole_file_gives_its_records() {
    let results = read(&MemoryFiles::new(&FILES));
    let places = results.places.unwrap().unwrap();
    let cars = results.cars.unwrap().unwrap();
    let locomotives = results.locomotives.unwrap().unwrap();
    let dcc = results.dcc.unwrap().unwrap();

    let places: Vec<_> = places.iter().map(|place| place.key.as_str()).collect();
    assert_eq!(places, ["1", "1s1"]);
    let cars: Vec<_> = cars.iter().map(|car| car.place.as_deref()).collect();
    assert_eq!(cars, [Some("1s1"), Some("1"), None, None, Some("1")]);
    assert_eq!(locomotives[0].road_number, "10");
    assert_eq!(locomotives[0].place.as_deref(), Some("1s1"));
    assert_eq!(locomotives[1].place, None);
    assert_eq!(dcc[0].key, "Old 10");
}

#[test]
fn a_file_that_jmri_never_made_gives_no_records_and_no_error() {
    let settings = "jmri-implementation.user-files=profile:drive";
    let empty_folder = MemoryFiles::new(&[(SETTINGS, settings)]).with_folder("drive");

    for files in [
        MemoryFiles::new(&[(SETTINGS, "# No files yet")]),
        empty_folder,
    ] {
        let results = read(&files);
        assert_eq!(results.places.unwrap(), None);
        assert_eq!(results.cars.unwrap(), None);
        assert_eq!(results.locomotives.unwrap(), None);
        assert_eq!(results.dcc.unwrap(), None);
    }
}

#[test]
fn a_file_with_only_a_backup_is_being_saved() {
    check_each_file(
        |file| profile_with(file, None).with_file(&format!("{file}.bak"), ""),
        "JMRI may be saving it",
    );
    let files = profile_with(CARS, None).with_file(&format!("{CARS}.bak"), "");
    let error = read(&files).cars.unwrap_err();
    let message = format!(
        "{} is missing. JMRI may be saving it now. If this message stays, the .bak file beside it may be an old backup",
        shown(CARS)
    );
    assert_eq!(error.to_string(), message);
    assert!(error.source().is_none());
}

#[test]
fn an_empty_file_is_being_saved() {
    check_each_file(|file| profile_with(file, Some("")), "is empty");
}

#[test]
fn a_file_cut_short_is_not_valid() {
    check_each_file(
        |file| profile_with(file, Some(&cut_short(file))),
        "is not valid: ",
    );
    let error = read(&profile_with(CARS, Some(&cut_short(CARS)))).cars;
    let error = error.unwrap_err();
    let cause = error.source().unwrap();
    assert!(cause.is::<RecordFileError>());
    let message = format!(
        "{} is not valid: {cause}. JMRI may be saving it now",
        shown(CARS)
    );
    assert_eq!(error.to_string(), message);
}

#[test]
fn the_error_from_opening_a_file_is_returned_unchanged() {
    check_each_file(
        |file| profile_with(file, None).with_unreadable(file),
        "is damaged",
    );
    let results = read(&MemoryFiles::new(&FILES).with_unreadable(CARS));
    assert!(results.cars.unwrap_err().is::<io::Error>());
}

#[test]
fn a_folder_that_cannot_be_listed_after_a_missing_file_is_an_error() {
    let results = read(&profile_with(CARS, None).with_unreadable("operations"));
    assert!(results.cars.unwrap_err().is::<io::Error>());
    assert!(matches!(results.places, Ok(Some(_))));
}

#[test]
fn a_missing_roster_folder_gives_a_reason_for_the_roster_records() {
    let [places, cars, locomotives, dcc] = reasons(read(&profile_with(ROSTER, None)));
    assert_eq!([places, cars, locomotives], [None, None, None]);
    assert!(dcc.unwrap().contains("shelf is missing"));
}

#[test]
fn the_roster_is_read_even_if_the_user_files_folder_cannot_be_read() {
    let settings = format!("{ON_SHELF}\njmri-implementation.user-files=profile:drive");
    let missing = profile_with(SETTINGS, Some(&settings));
    let unreadable = profile_with(SETTINGS, Some(&settings)).with_unreadable("drive");

    for (files, problem) in [(missing, "is missing"), (unreadable, "is damaged")] {
        let results = read(&files);
        let dcc = results.dcc.as_ref().unwrap().as_ref().unwrap();
        assert_eq!(dcc[0].key, "Old 10");

        let [places, cars, locomotives, _] = reasons(results);
        let expected = format!("{} {problem}", shown("drive"));

        for reason in [places, cars, locomotives] {
            assert!(reason.unwrap().starts_with(&expected));
        }
    }
}

#[test]
fn a_folder_that_is_not_a_profile_gives_every_type_the_same_error() {
    let results = read(&MemoryFiles::new(&[]).with_folder(""));
    let error = results.cars.as_ref().unwrap_err().downcast_ref();
    assert!(matches!(error, Some(JmriStorageError::NotAProfile(_))));
    let reasons = reasons(results);
    assert!(
        reasons
            .iter()
            .all(|reason| reason.is_some() && *reason == reasons[0])
    );
}

// If the locations file cannot be read, we have no list of locations to check
// the cars against. We use the place that JMRI saved for each car. One car was
// saved without a location ID. We expect its place to be `None`. Another car
// was saved with a location and a track. That track belongs to a different
// location. We can tell because a track's ID starts with the ID of its
// location. We ignore that track and keep the car's location.
#[test]
fn a_car_keeps_its_place_while_the_locations_cannot_be_read() {
    let expected = [Some("1s1"), Some("1"), Some("9s1"), None, Some("1")];

    for files in [
        profile_with(LOCATIONS, None),
        profile_with(LOCATIONS, Some("")),
    ] {
        let results = read(&files);
        let cars = results.cars.unwrap().unwrap();
        let places: Vec<_> = cars.iter().map(|car| car.place.as_deref()).collect();
        assert_eq!(places, expected);
        let locomotives = results.locomotives.unwrap().unwrap();
        let places: Vec<_> = locomotives
            .iter()
            .map(|item| item.place.as_deref())
            .collect();
        assert_eq!(places, [Some("1s1"), Some("9")]);
    }
}

// Someone adds a location and moves a car and a locomotive there. They do this
// just after we read the locations.
struct MovedLate {
    before: MemoryFiles,
    after: MemoryFiles,
    moved: Cell<bool>,
}

impl LayoutFiles for MovedLate {
    fn layout_folder(&self) -> &Path {
        self.before.layout_folder()
    }

    fn read(&self, file: &Path) -> ReadResult<Vec<u8>> {
        if self.moved.get() {
            return self.after.read(file);
        }

        self.moved.set(file.ends_with(LOCATIONS));
        self.before.read(file)
    }

    fn list(&self, folder: &Path) -> ReadResult<Vec<PathBuf>> {
        self.before.list(folder)
    }
}

#[test]
fn a_move_to_a_new_location_during_the_read_loses_no_place() {
    let cars = r#"<operations-config><cars>
        <car roadName="PHW" roadNumber="300" locationId="2"/>
    </cars></operations-config>"#;
    let locomotives = r#"<operations-config><engines>
        <engine roadName="PHW" roadNumber="10" locationId="2"/>
    </engines></operations-config>"#;
    let files = MovedLate {
        before: MemoryFiles::new(&FILES),
        after: MemoryFiles::new(&FILES)
            .with_file(CARS, cars)
            .with_file(LOCOMOTIVES, locomotives),
        moved: Cell::new(false),
    };

    let results = read(&files);

    let cars = results.cars.unwrap().unwrap();
    assert_eq!(cars[0].place.as_deref(), Some("1s1"));
    let locomotives = results.locomotives.unwrap().unwrap();
    assert_eq!(locomotives[0].place.as_deref(), Some("1s1"));
}

// JMRI writes the cars just after we try to read them.
struct WrittenLate(MemoryFiles);

impl LayoutFiles for WrittenLate {
    fn layout_folder(&self) -> &Path {
        self.0.layout_folder()
    }

    fn read(&self, file: &Path) -> ReadResult<Vec<u8>> {
        if file.ends_with(CARS) {
            Ok(None)
        } else {
            self.0.read(file)
        }
    }

    fn list(&self, folder: &Path) -> ReadResult<Vec<PathBuf>> {
        self.0.list(folder)
    }
}

#[test]
fn a_file_written_after_we_looked_for_it_is_being_saved() {
    let [_, cars, ..] = reasons(read(&WrittenLate(MemoryFiles::new(&FILES))));
    assert!(cars.unwrap().contains("JMRI may be saving it"));
}
