//! These tests open a copy of a sample layout. Some tests also change files in
//! the copy. Each copy keeps its files in a folder named `drive`. We treat that
//! folder as a drive that someone can unplug.

use std::collections::BTreeSet;
use std::error::Error;
use std::num::NonZeroU8;
use std::path::Path;
use std::sync::mpsc;
use std::{fs, io, thread};

use dispatchrr_equipment::{
    CopyForm, EquipmentAnswers, EquipmentFolders, EquipmentStorage, ItemKeys, ItemPlace,
    LabelCodes, LayoutFiles, LayoutSettings, NamedPlace, PlaceSettings, Role,
};
use dispatchrr_jmri_storage::{JmriStorage, JmriStorageError};
use dispatchrr_server::open_layout::{MissingFolder, OpenLayout, RecordType};
use dispatchrr_server_shell::last_good_copy::{LastGoodCopy, UnknownFolder};
use dispatchrr_server_shell::layout_access::{AccessError, LayoutAccess};
use tempfile::TempDir;

const LAYOUTS: &str = "../jmri-records/tests/layouts";
const SETTINGS: &str = "profile/profile.properties";
const ON_DRIVE: &str = "jmri-implementation.user-files=profile:drive";
const FILES: [&str; 4] = [
    "operations/OperationsLocationRoster.xml",
    "operations/OperationsCarRoster.xml",
    "operations/OperationsEngineRoster.xml",
    "roster.xml",
];

// One pair for each file in FILES. The first value is the number of records
// from that file. The second value is true if the records have an error.
type Seen = [(Option<usize>, bool); 4];
const ALL_GOOD: Seen = [
    (Some(10), false),
    (Some(6), false),
    (Some(5), false),
    (Some(3), false),
];

// The sample layout has 6 cars and 5 locomotives in Operations. The roster has
// 2 more locomotives.
const ALL_ITEMS: usize = 13;

fn copy_sample() -> io::Result<(TempDir, OpenLayout)> {
    copy_layout("sample.jmri")
}

fn copy_layout(name: &str) -> io::Result<(TempDir, OpenLayout)> {
    let original = Path::new(LAYOUTS).join(name);
    let folder = tempfile::tempdir()?;
    let profile = folder.path();
    fs::create_dir_all(profile.join("drive").join("operations"))?;
    fs::create_dir(profile.join("profile"))?;
    fs::write(profile.join(SETTINGS), ON_DRIVE)?;

    for name in FILES {
        fs::copy(original.join(name), profile.join("drive").join(name))?;
    }

    let layout = open(profile);
    Ok((folder, layout))
}

fn open(profile: &Path) -> OpenLayout {
    open_again(profile, &BTreeSet::new())
}

fn open_again(profile: &Path, had_types: &BTreeSet<RecordType>) -> OpenLayout {
    let access = LayoutAccess::new(profile.to_owned(), vec![]);
    OpenLayout::new(Box::new(JmriStorage::default()), access, had_types)
}

fn entries<T>(copy: &LastGoodCopy<Vec<T>>) -> (Option<usize>, bool) {
    (copy.contents().map(Vec::len), copy.error().is_some())
}

fn seen(layout: &OpenLayout) -> Seen {
    [
        entries(layout.places()),
        entries(layout.cars()),
        entries(layout.locomotives()),
        entries(layout.dcc()),
    ]
}

fn codes_after_road_number() -> LayoutSettings {
    LayoutSettings {
        label_codes: LabelCodes::AfterRoadNumber(NonZeroU8::MIN.saturating_add(3)),
        copy_form: CopyForm::Plain,
        places: [].into(),
    }
}

fn count_items(layout: &OpenLayout) -> Option<usize> {
    layout.inventory_items(None).map(|items| items.len())
}

// The user files and the roster are in two folders outside the profile. The
// settings name both folders with absolute paths.
#[test]
fn folders_outside_the_profile_are_read() {
    let others = tempfile::tempdir().unwrap();
    let (files, roster) = (others.path().join("files"), others.path().join("roster"));
    fs::create_dir_all(files.join("operations")).unwrap();
    fs::create_dir(&roster).unwrap();
    let original = Path::new(LAYOUTS).join("sample.jmri");

    for name in &FILES[..3] {
        fs::copy(original.join(name), files.join(name)).unwrap();
    }

    fs::copy(original.join(FILES[3]), roster.join(FILES[3])).unwrap();
    let profile = tempfile::tempdir().unwrap();
    fs::create_dir(profile.path().join("profile")).unwrap();
    let written = |folder: &Path| folder.to_str().unwrap().replace('\\', "/");
    let settings = format!(
        "jmri-implementation.user-files={}\njmri-jmrit-roster.directory={}",
        written(&files),
        written(&roster)
    );
    fs::write(profile.path().join(SETTINGS), settings).unwrap();
    let mut layout = open(profile.path());

    layout.refresh();

    assert_eq!(seen(&layout), ALL_GOOD);
}

// The user files are on another computer that nobody has approved. Dispatch-R
// must not read anything from it.
#[test]
fn user_files_on_another_computer_are_not_read() {
    let profile = tempfile::tempdir().unwrap();
    fs::create_dir(profile.path().join("profile")).unwrap();
    let settings = "jmri-implementation.user-files=//server.invalid/share";
    fs::write(profile.path().join(SETTINGS), settings).unwrap();
    let mut layout = open(profile.path());

    layout.refresh();

    let error = layout.cars().error().unwrap();
    let refused = error.downcast_ref();
    assert!(
        matches!(refused, Some(AccessError::NotApproved(path, Some(share)))
        if path == Path::new("//server.invalid/share")
            && share.to_string() == r"\\server.invalid\share")
    );
    assert_eq!(
        error.to_string().matches("//server.invalid/share").count(),
        1
    );
    assert_eq!(seen(&layout), [(None, true); 4]);
}

// The roster is on another computer that nobody has approved. Dispatch-R still
// reads the user files.
#[test]
fn a_roster_on_another_computer_is_not_read() {
    let (folder, mut layout) = copy_sample().unwrap();
    let settings = format!("{ON_DRIVE}\njmri-jmrit-roster.directory=//server.invalid/share");
    fs::write(folder.path().join(SETTINGS), settings).unwrap();

    layout.refresh();

    let error = layout.dcc().error().unwrap().downcast_ref();
    assert!(
        matches!(error, Some(AccessError::NotApproved(_, Some(share)))
        if share.to_string() == r"\\server.invalid\share")
    );
    let mut expected = ALL_GOOD;
    expected[3] = (None, true);
    assert_eq!(seen(&layout), expected);
}

// This test puts a file where the user-files folder should be. Reading the
// folder then fails.
#[test]
fn a_user_files_folder_that_cannot_be_read_is_named() {
    let (folder, mut layout) = copy_sample().unwrap();
    let drive = folder.path().join("drive");
    fs::remove_dir_all(&drive).unwrap();
    fs::write(&drive, "").unwrap();

    layout.refresh();

    let error = layout.cars().error().unwrap();
    let unreadable = error.downcast_ref();
    assert!(matches!(unreadable, Some(AccessError::Unreadable(path, _)) if *path == drive));
    assert_eq!(
        error
            .to_string()
            .matches(&drive.display().to_string())
            .count(),
        1
    );
    assert!(error.source().unwrap().is::<io::Error>());
}

// [JMRI](https://www.jmri.org/) empties its settings for a moment while it
// saves them. This storage module imitates that moment by naming no folders.
// The settings are back when the module reads the records.
#[derive(Debug)]
struct EmptyAtFirst(JmriStorage);

impl EquipmentStorage for EmptyAtFirst {
    fn folders(&self, _: &dyn LayoutFiles) -> EquipmentFolders {
        EquipmentFolders::default()
    }

    fn read(&self, files: &dyn LayoutFiles) -> EquipmentAnswers {
        self.0.read(files)
    }
}

#[test]
fn a_type_with_no_known_folder_is_an_error_and_not_an_empty_list() {
    let (folder, _) = copy_sample().unwrap();
    fs::remove_dir_all(folder.path().join("drive")).unwrap();
    let access = LayoutAccess::new(folder.path().to_owned(), vec![]);
    let mut layout = OpenLayout::new(
        Box::new(EmptyAtFirst(JmriStorage::default())),
        access,
        &BTreeSet::new(),
    );

    layout.refresh();

    assert_eq!(seen(&layout), [(None, true); 4]);
    let error = layout.cars().error().unwrap().downcast_ref();
    assert_eq!(error, Some(&UnknownFolder));
}

#[test]
fn a_missing_profile_folder_gives_every_type_its_error() {
    let (folder, mut layout) = copy_sample().unwrap();
    layout.refresh();
    let profile = folder.path().to_owned();
    let moved = profile.with_extension("moved");
    fs::rename(&profile, &moved).unwrap();
    layout.refresh();
    fs::rename(&moved, &profile).unwrap();
    assert_eq!(seen(&layout), ALL_GOOD.map(|(count, _)| (count, true)));
    let expected = MissingFolder(profile);
    let missing = Some(&expected);
    assert_eq!(layout.places().error().unwrap().downcast_ref(), missing);
    assert_eq!(layout.cars().error().unwrap().downcast_ref(), missing);
    assert_eq!(
        layout.locomotives().error().unwrap().downcast_ref(),
        missing
    );
    assert_eq!(layout.dcc().error().unwrap().downcast_ref(), missing);
}

#[test]
fn a_file_missing_or_cut_short_on_a_refresh_keeps_its_contents() {
    for (file, name) in FILES.iter().enumerate() {
        let (folder, mut layout) = copy_sample().unwrap();
        let path = folder.path().join("drive").join(name);
        let whole = fs::read(&path).unwrap();
        let mut expected = ALL_GOOD;
        expected[file].1 = true;
        layout.refresh();
        assert_eq!(seen(&layout), ALL_GOOD);

        fs::write(&path, &whole[..whole.len() / 2]).unwrap();
        layout.refresh();
        assert_eq!(seen(&layout), expected);

        fs::remove_file(&path).unwrap();
        layout.refresh();
        assert_eq!(seen(&layout), expected);
        assert_eq!(count_items(&layout), Some(ALL_ITEMS));

        fs::write(&path, &whole).unwrap();
        layout.refresh();
        assert_eq!(seen(&layout), ALL_GOOD);
    }
}

#[test]
fn a_drive_that_goes_away_keeps_everything_until_it_comes_back() {
    let (folder, mut layout) = copy_sample().unwrap();
    let drive = folder.path().join("drive");
    let unplugged = folder.path().join("unplugged");

    fs::rename(&drive, &unplugged).unwrap();
    layout.refresh();
    assert_eq!(seen(&layout), [(None, true); 4]);
    assert_eq!(count_items(&layout), None);

    for _ in 0..2 {
        fs::rename(&unplugged, &drive).unwrap();
        layout.refresh();
        assert_eq!(seen(&layout), ALL_GOOD);

        fs::rename(&drive, &unplugged).unwrap();
        layout.refresh();
        assert_eq!(seen(&layout), ALL_GOOD.map(|(count, _)| (count, true)));
        assert_eq!(count_items(&layout), Some(ALL_ITEMS));
        let error = layout.cars().error().unwrap();
        assert_eq!(error.downcast_ref(), Some(&MissingFolder(drive.clone())));
        assert!(
            error
                .to_string()
                .ends_with("Its drive may not be connected")
        );
    }
}

#[test]
fn a_file_that_goes_away_before_a_restart_is_not_an_empty_list() {
    let types = [
        RecordType::Places,
        RecordType::Cars,
        RecordType::Locomotives,
        RecordType::Dcc,
    ];

    for (file, name) in FILES.iter().enumerate() {
        let (folder, mut layout) = copy_sample().unwrap();
        fs::remove_file(folder.path().join("drive").join(name)).unwrap();
        let mut expected = ALL_GOOD;

        // This layout never had the file.
        layout.refresh();
        expected[file] = (Some(0), false);
        assert_eq!(seen(&layout), expected);
        let mut had_types: BTreeSet<_> = types.into();
        had_types.remove(&types[file]);
        assert_eq!(layout.had_types(), had_types);

        // This layout had only that file before the restart.
        let mut layout = open_again(folder.path(), &[types[file]].into());
        layout.refresh();
        expected[file] = (None, true);
        assert_eq!(seen(&layout), expected);
        assert_eq!(layout.had_types(), types.into());
    }
}

#[test]
fn a_roster_folder_that_goes_away_affects_only_the_roster() {
    let (folder, mut layout) = copy_sample().unwrap();
    let drive = folder.path().join("drive");
    let shelf = folder.path().join("shelf");
    let settings = format!("{ON_DRIVE}\njmri-jmrit-roster.directory=profile:shelf");
    fs::write(folder.path().join(SETTINGS), settings).unwrap();
    let mut expected = ALL_GOOD;

    layout.refresh();
    expected[3] = (None, true);
    assert_eq!(seen(&layout), expected);
    assert_eq!(count_items(&layout), Some(11));

    fs::create_dir(&shelf).unwrap();
    fs::rename(drive.join(FILES[3]), shelf.join(FILES[3])).unwrap();
    layout.refresh();
    assert_eq!(seen(&layout), ALL_GOOD);

    // We move the roster's folder and empty the list of cars.
    fs::rename(&shelf, folder.path().join("unplugged")).unwrap();
    fs::write(
        drive.join(FILES[1]),
        "<operations-config><cars/></operations-config>",
    )
    .unwrap();
    layout.refresh();
    expected = ALL_GOOD;
    expected[1].0 = Some(0);
    expected[3].1 = true;
    assert_eq!(seen(&layout), expected);
    let error = layout.dcc().error().unwrap().downcast_ref();
    assert_eq!(error, Some(&MissingFolder(shelf)));
}

#[test]
fn a_roster_setting_that_cannot_be_used_keeps_the_roster() {
    let (folder, mut layout) = copy_sample().unwrap();
    let settings = format!("{ON_DRIVE}\njmri-jmrit-roster.directory=trains");
    layout.refresh();

    fs::write(folder.path().join(SETTINGS), settings).unwrap();
    layout.refresh();

    let mut expected = ALL_GOOD;
    expected[3].1 = true;
    assert_eq!(seen(&layout), expected);
    let error = layout.dcc().error().unwrap().downcast_ref();
    assert!(matches!(error, Some(JmriStorageError::Roster(..))));
}

// This test saves the cars 100 times. Each save starts without a .bak. The test
// renames the file, waits for a read to finish, and then writes the new file.
#[test]
fn a_file_is_never_taken_for_no_file_during_a_save() {
    for _ in 0..100 {
        let (folder, _) = copy_sample().unwrap();
        let file = folder.path().join("drive").join(FILES[1]);

        let (read_ended, reads) = mpsc::channel();
        let save = thread::spawn(move || {
            let cars = fs::read(&file)?;
            fs::rename(&file, file.with_extension("xml.bak"))?;
            reads.try_iter().for_each(drop);
            reads.recv().map_err(io::Error::other)?;
            fs::write(&file, cars)
        });

        // The saving thread ends once it has written the file. After that,
        // sending to the thread fails and the loop stops.
        loop {
            let mut layout = open(folder.path());
            layout.refresh();
            assert_ne!(layout.cars().contents().map(Vec::len), Some(0));

            if read_ended.send(()).is_err() {
                break;
            }
        }

        save.join().unwrap().unwrap();
    }
}

#[test]
fn the_inventory_list_uses_the_settings() {
    let (_folder, mut layout) = copy_sample().unwrap();
    layout.refresh();
    let items = layout
        .inventory_items(Some(&codes_after_road_number()))
        .unwrap();
    assert!(items.iter().all(|item| item.needs_label_code));
}

#[test]
fn the_sample_layout_has_a_car_in_a_box_and_two_items_on_the_workbench() {
    let (_folder, mut layout) = copy_sample().unwrap();
    layout.refresh();
    let places = [("4", Role::Storage), ("5", Role::Shop)].map(|(key, role)| {
        let (role, label_codes) = (Some(role), None);
        (key.to_owned(), PlaceSettings { role, label_codes })
    });
    let settings = LayoutSettings {
        label_codes: LabelCodes::Unused,
        copy_form: CopyForm::Plain,
        places: places.into(),
    };
    let items = layout.inventory_items(Some(&settings)).unwrap();

    let named = |key: &str, name: &str| NamedPlace {
        key: key.to_owned(),
        name: name.to_owned(),
    };
    let box_a1 = ItemPlace {
        place: named("4s1", "Box A1"),
        inside: vec![named("4", "Storage shelf")],
    };
    let in_box = &items[2];
    assert_eq!(in_box.place, Some(box_a1));
    assert_eq!(in_box.road_number.copy_number.as_deref(), Some("7"));
    assert_eq!(in_box.owner, "Sam");
    assert!(in_box.out_of_service);

    let in_shop = items.iter().filter(|item| item.shop.is_some());
    let road_numbers: Vec<_> = in_shop.map(|item| item.full_road_number.as_str()).collect();
    assert_eq!(road_numbers, ["200", "11"]);
}

// In the sample layout, only PHW 10 is in both Operations and the roster.
// Operations has four other locomotives. The roster also has C&E 1701 and a
// display model with no road number.
#[test]
fn the_sample_layout_has_six_unpaired_locomotives() {
    let (_folder, mut layout) = copy_sample().unwrap();
    layout.refresh();
    let items = layout.inventory_items(None).unwrap();
    let unpaired = items.iter().filter(|item| item.is_unpaired());
    let road_numbers: Vec<_> = unpaired
        .map(|item| item.full_road_number.as_str())
        .collect();
    assert_eq!(road_numbers, ["5", "6", "10B", "11", "1701", ""]);
}

#[test]
fn every_item_of_the_large_railroad_is_listed() {
    let (_folder, mut layout) = copy_layout("mega.jmri").unwrap();
    layout.refresh();
    let items = layout
        .inventory_items(Some(&codes_after_road_number()))
        .unwrap();
    let (cars, locomotives): (Vec<_>, Vec<_>) = items
        .iter()
        .partition(|item| matches!(item.keys, ItemKeys::Car(_)));
    assert_eq!(cars.len(), 13_000);
    assert_eq!(locomotives.len(), 5_000);
    assert!(items.iter().all(|item| !item.is_unpaired()));
}
