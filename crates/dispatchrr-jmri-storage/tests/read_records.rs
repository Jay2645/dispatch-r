//! These tests read made-up [JMRI](https://www.jmri.org/) profiles from memory.
//! Each test checks one possible result of reading a profile.

mod common;

use std::io;
use std::path::{Path, PathBuf};

use common::{LAYOUT, MemoryFiles};
use dispatchrr_equipment::{Answer, EquipmentAnswers, EquipmentStorage, LayoutFiles};
use dispatchrr_jmri_storage::{JmriStorage, JmriStorageError};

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
        </cars></operations-config>"#,
    ),
    (
        LOCOMOTIVES,
        r#"<operations-config><engines>
            <engine roadName="PHW" roadNumber="10" locationId="1" secLocationId="1s1"/>
        </engines></operations-config>"#,
    ),
    (
        ROSTER,
        r#"<roster-config><roster>
            <locomotive id="Old 10" roadName="PHW" roadNumber="10"/>
        </roster></roster-config>"#,
    ),
];

// Makes a test profile and puts `text` in the file `changed`. If `text` is
// `None`, the profile does not have that file.
fn profile_with(changed: &str, text: Option<&str>) -> MemoryFiles {
    let files = FILES.into_iter().filter_map(|(name, original)| {
        let text = if name == changed { text? } else { original };
        Some((name, text))
    });
    MemoryFiles::new(&files.collect::<Vec<_>>())
}

fn read(files: &dyn LayoutFiles) -> EquipmentAnswers {
    JmriStorage::default().read(files)
}

// Returns the reason why each type could not be read. The order is places,
// cars, locomotives, and DCC. `None` means that the type was read or that the
// profile has no file for it.
fn reasons(answers: EquipmentAnswers) -> [Option<String>; 4] {
    [
        answers.places.err(),
        answers.cars.err(),
        answers.locomotives.err(),
        answers.dcc.err(),
    ]
    .map(|reason| Some(reason?.to_string()))
}

// Reads the profile with one type of file changed at a time. Checks that only
// this type has a reason, and that the reason starts with the file's path.
fn check_each_file(change: impl Fn(&str) -> MemoryFiles, expected: &str) {
    for (index, file) in [LOCATIONS, CARS, LOCOMOTIVES, ROSTER]
        .into_iter()
        .enumerate()
    {
        for (other, reason) in reasons(read(&change(file))).into_iter().enumerate() {
            let path: PathBuf = Path::new(LAYOUT).join(file).components().collect();
            let path = path.display().to_string();
            let is_expected = reason
                .as_ref()
                .is_some_and(|reason| reason.starts_with(&path) && reason.contains(expected));
            assert_eq!(is_expected, other == index, "{file}: {reason:?}");
            assert_eq!(reason.is_some(), other == index, "{file}: {reason:?}");
        }
    }
}

#[test]
fn a_whole_file_gives_its_records() {
    let answers = read(&MemoryFiles::new(&FILES));
    let places = answers.places.unwrap().unwrap();
    let cars = answers.cars.unwrap().unwrap();
    let locomotives = answers.locomotives.unwrap().unwrap();
    let dcc = answers.dcc.unwrap().unwrap();

    let places: Vec<_> = places.iter().map(|place| place.key.as_str()).collect();
    assert_eq!(places, ["1", "1s1"]);
    let cars: Vec<_> = cars.iter().map(|car| car.place.as_deref()).collect();
    assert_eq!(cars, [Some("1s1"), Some("1"), None]);
    assert_eq!(locomotives[0].road_number, "10");
    assert_eq!(dcc[0].key, "Old 10");
}

#[test]
fn a_file_that_jmri_never_made_is_not_there() {
    let settings = "jmri-implementation.user-files=profile:drive";
    let empty_folder = MemoryFiles::new(&[(SETTINGS, settings)]).with_folder("drive");

    for files in [
        MemoryFiles::new(&[(SETTINGS, "# No files yet")]),
        empty_folder,
    ] {
        let answers = read(&files);
        assert_eq!(answers.places.unwrap(), None);
        assert_eq!(answers.cars.unwrap(), None);
        assert_eq!(answers.locomotives.unwrap(), None);
        assert_eq!(answers.dcc.unwrap(), None);
    }
}

#[test]
fn a_file_with_only_a_backup_is_being_saved() {
    check_each_file(
        |file| profile_with(file, None).with_file(&format!("{file}.bak"), ""),
        "JMRI may be saving it",
    );
}

#[test]
fn an_empty_file_is_being_saved() {
    check_each_file(|file| profile_with(file, Some("")), "is empty");
}

#[test]
fn a_file_cut_short_is_not_valid() {
    check_each_file(|file| profile_with(file, Some("<opera")), "is not valid");
}

#[test]
fn a_file_that_cannot_be_opened_gives_the_reason_it_was_handed() {
    check_each_file(
        |file| profile_with(file, None).with_unreadable(file),
        "is damaged",
    );
    let answers = read(&MemoryFiles::new(&FILES).with_unreadable(CARS));
    assert!(answers.cars.unwrap_err().is::<io::Error>());
}

#[test]
fn a_missing_roster_folder_gives_a_reason_for_the_roster_records() {
    let [places, cars, locomotives, dcc] = reasons(read(&profile_with(ROSTER, None)));
    assert_eq!([places, cars, locomotives], [None, None, None]);
    assert!(dcc.unwrap().contains("shelf is missing"));
}

#[test]
fn a_folder_that_is_not_a_profile_has_one_reason_for_every_type() {
    let answers = read(&MemoryFiles::new(&[]));
    let error = answers.cars.as_ref().unwrap_err().downcast_ref();
    assert!(matches!(error, Some(JmriStorageError::MissingFolder(_))));
    let reasons = reasons(answers);
    assert!(
        reasons
            .iter()
            .all(|reason| reason.is_some() && *reason == reasons[0])
    );
}

// We cannot check a car's location or track if the locations file cannot be
// read. Each car keeps the place that JMRI saved for the car.
#[test]
fn a_car_keeps_its_place_while_the_locations_cannot_be_read() {
    let expected = [Some("1s1"), Some("1"), Some("9s1")];

    for files in [
        profile_with(LOCATIONS, None),
        profile_with(LOCATIONS, Some("")),
    ] {
        let cars = read(&files).cars.unwrap().unwrap();
        let places: Vec<_> = cars.iter().map(|car| car.place.as_deref()).collect();
        assert_eq!(places, expected);
    }
}

// JMRI writes the cars just after we try to read them.
struct WrittenLate(MemoryFiles);

impl LayoutFiles for WrittenLate {
    fn layout_folder(&self) -> &Path {
        self.0.layout_folder()
    }

    fn read(&self, file: &Path) -> Answer<Vec<u8>> {
        if file.ends_with(CARS) {
            Ok(None)
        } else {
            self.0.read(file)
        }
    }

    fn list(&self, folder: &Path) -> Answer<Vec<PathBuf>> {
        self.0.list(folder)
    }
}

#[test]
fn a_file_written_after_we_looked_for_it_is_being_saved() {
    let [_, cars, ..] = reasons(read(&WrittenLate(MemoryFiles::new(&FILES))));
    assert!(cars.unwrap().contains("JMRI may be saving it"));
}
