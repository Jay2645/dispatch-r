//! These tests open a copy of a sample layout. Some tests also change files in
//! the copy.

mod common;

use std::error::Error;
use std::num::NonZeroU8;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{fs, io};

use common::{FILES, ON_DRIVE, SETTINGS};
use dispatchrr_equipment::{
    CopyForm, EquipmentFolders, EquipmentResults, EquipmentStorage, InventoryItem, ItemKeys,
    ItemPlace, LabelCodes, LayoutFiles, LayoutSettings, NamedPlace, PlaceSettings, ReadError,
    RecordType, Role,
};
use dispatchrr_inventory::{LayoutPart, UnreadablePart};
use dispatchrr_jmri_storage::{JmriStorage, JmriStorageError};
use dispatchrr_server::open_layout::{MissingFolder, OpenLayout};
use dispatchrr_server_shell::last_good_copy::{LastGoodCopy, UnknownFolder};
use dispatchrr_server_shell::layout_access::{AccessError, LayoutAccess};
use tempfile::TempDir;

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
    let folder = tempfile::tempdir()?;
    common::copy_layout(name, folder.path())?;
    let layout = open(folder.path());
    Ok((folder, layout))
}

fn open(profile: &Path) -> OpenLayout {
    let access = LayoutAccess::new(profile.to_owned(), vec![]);
    OpenLayout::new(Box::new(JmriStorage::default()), access)
}

fn entries<T>(copy: &LastGoodCopy<Vec<T>>) -> (Option<usize>, bool) {
    (copy.contents().map(Vec::len), copy.error().is_some())
}

fn unreadable_parts(layout: &OpenLayout) -> Vec<LayoutPart> {
    let parts = layout.unreadable_parts().into_iter();
    parts.map(|unreadable| unreadable.part).collect()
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

fn count_unpaired(layout: &OpenLayout) -> Option<usize> {
    let items = layout.inventory_items(None)?;
    Some(items.iter().filter(|item| item.is_unpaired()).count())
}

#[test]
fn folders_outside_the_profile_are_read() {
    let (folder, _) = copy_sample().unwrap();
    let drive = folder.path().join("drive");
    let shelf = folder.path().join("shelf");
    fs::create_dir(&shelf).unwrap();
    fs::rename(drive.join(FILES[3]), shelf.join(FILES[3])).unwrap();

    let profile = tempfile::tempdir().unwrap();
    fs::create_dir(profile.path().join("profile")).unwrap();
    let written = |folder: &Path| folder.to_str().unwrap().replace('\\', "/");
    let settings = format!(
        "jmri-implementation.user-files={}\njmri-jmrit-roster.directory={}",
        written(&drive),
        written(&shelf)
    );
    fs::write(profile.path().join(SETTINGS), settings).unwrap();
    let mut layout = open(profile.path());

    layout.refresh();

    assert_eq!(seen(&layout), ALL_GOOD);
}

// The user files are on another computer that nobody has approved. Dispatch-R
// must not read them.
#[test]
fn user_files_on_another_computer_are_not_read() {
    let (folder, mut layout) = copy_sample().unwrap();
    layout.refresh();
    let settings = "jmri-implementation.user-files=//server.invalid/share";
    fs::write(folder.path().join(SETTINGS), settings).unwrap();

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
        matches!(error, Some(AccessError::NotApproved(path, Some(share)))
        if path == Path::new("//server.invalid/share")
            && share.to_string() == r"\\server.invalid\share")
    );
    let mut expected = ALL_GOOD;
    expected[3] = (None, true);
    assert_eq!(seen(&layout), expected);
}

// This test deletes the user-files folder and creates a file with the same
// name. Dispatch-R tries to read the file as a folder and gets an error.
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

// This storage module names a folder on a drive that is not connected. It
// returns `Ok(None)` for every type of record.
#[derive(Debug)]
struct UnpluggedDrive;

impl EquipmentStorage for UnpluggedDrive {
    fn folders(&self, files: &dyn LayoutFiles) -> EquipmentFolders {
        let drive = Some(files.layout_folder().join("drive"));
        EquipmentFolders {
            places: drive.clone(),
            cars: drive.clone(),
            locomotives: drive.clone(),
            dcc: drive,
        }
    }

    fn read(&self, _: &dyn LayoutFiles) -> EquipmentResults {
        EquipmentResults {
            places: Ok(None),
            cars: Ok(None),
            locomotives: Ok(None),
            dcc: Ok(None),
        }
    }

    fn file_name(&self, records: RecordType, error: &ReadError) -> Option<String> {
        JmriStorage::default().file_name(records, error)
    }
}

#[test]
fn a_type_on_an_unplugged_drive_is_an_error_and_not_an_empty_list() {
    let folder = tempfile::tempdir().unwrap();
    let access = LayoutAccess::new(folder.path().to_owned(), vec![]);
    let mut layout = OpenLayout::new(Box::new(UnpluggedDrive), access);

    layout.refresh();

    assert_eq!(seen(&layout), [(None, true); 4]);
    let error = layout.cars().error().unwrap().downcast_ref();
    assert_eq!(error, Some(&MissingFolder(folder.path().join("drive"))));
}

// [JMRI](https://www.jmri.org/) empties its settings for a moment while it
// saves them. This storage module acts like JMRI in the middle of a save. The
// settings are still empty when the server asks for the layout's folders. The
// module cannot find any folders. By the time the server asks for the records,
// the settings are back.
#[derive(Debug)]
struct EmptyAtFirst(JmriStorage);

impl EquipmentStorage for EmptyAtFirst {
    fn folders(&self, _: &dyn LayoutFiles) -> EquipmentFolders {
        EquipmentFolders::default()
    }

    fn read(&self, files: &dyn LayoutFiles) -> EquipmentResults {
        self.0.read(files)
    }

    fn file_name(&self, records: RecordType, error: &ReadError) -> Option<String> {
        self.0.file_name(records, error)
    }
}

#[test]
fn a_type_with_no_known_folder_is_an_error_and_not_an_empty_list() {
    let (folder, _) = copy_sample().unwrap();
    let drive = folder.path().join("drive");
    fs::remove_dir_all(&drive).unwrap();
    fs::create_dir(&drive).unwrap();
    let access = LayoutAccess::new(folder.path().to_owned(), vec![]);
    let mut layout = OpenLayout::new(Box::new(EmptyAtFirst(JmriStorage::default())), access);

    layout.refresh();

    assert_eq!(seen(&layout), [(None, true); 4]);
    let error = layout.cars().error().unwrap().downcast_ref();
    assert_eq!(error, Some(&UnknownFolder));
}

fn assert_every_error_names(layout: &OpenLayout, folder: PathBuf) {
    let places = layout.places().error();
    let cars = layout.cars().error();
    let locomotives = layout.locomotives().error();
    let dcc = layout.dcc().error();
    let errors = [places, cars, locomotives, dcc].map(|error| error?.downcast_ref());
    assert_eq!(errors, [Some(&MissingFolder(folder)); 4]);
}

#[test]
fn a_missing_profile_folder_gives_every_type_an_error() {
    let (folder, mut layout) = copy_sample().unwrap();
    layout.refresh();
    let profile = folder.path().to_owned();
    let moved = profile.with_extension("moved");
    fs::rename(&profile, &moved).unwrap();
    layout.refresh();
    fs::rename(&moved, &profile).unwrap();
    assert_eq!(seen(&layout), ALL_GOOD.map(|(count, _)| (count, true)));
    assert_every_error_names(&layout, profile);
}

// This made-up program keeps every type of record on one drive. Someone unplugs
// the drive or plugs it in while the storage module is reading the records. The
// module finds no records.
#[derive(Debug)]
struct MovesItsDrive {
    drive: PathBuf,
    from: PathBuf,
    to: PathBuf,
}

impl EquipmentStorage for MovesItsDrive {
    fn folders(&self, _: &dyn LayoutFiles) -> EquipmentFolders {
        let drive = Some(self.drive.clone());
        EquipmentFolders {
            places: drive.clone(),
            cars: drive.clone(),
            locomotives: drive.clone(),
            dcc: drive,
        }
    }

    fn read(&self, _: &dyn LayoutFiles) -> EquipmentResults {
        assert!(fs::rename(&self.from, &self.to).is_ok());
        EquipmentResults {
            places: Ok(None),
            cars: Ok(None),
            locomotives: Ok(None),
            dcc: Ok(None),
        }
    }

    fn file_name(&self, records: RecordType, error: &ReadError) -> Option<String> {
        JmriStorage::default().file_name(records, error)
    }
}

// Reads a layout once. During the read, the folder `from` is renamed to `to`.
fn refresh_during_move(from: &str, to: &str) -> io::Result<(PathBuf, OpenLayout)> {
    let folder = tempfile::tempdir()?;
    let path = folder.path();
    let layout_folder = path.join("layout");
    fs::create_dir_all(&layout_folder)?;
    fs::create_dir_all(path.join(from))?;
    let storage = MovesItsDrive {
        drive: path.join("drive"),
        from: path.join(from),
        to: path.join(to),
    };
    let access = LayoutAccess::new(layout_folder, vec![]);
    let mut layout = OpenLayout::new(Box::new(storage), access);
    layout.refresh();
    Ok((path.to_owned(), layout))
}

fn assert_every_type_is_missing(layout: &OpenLayout, folder: PathBuf) {
    assert_eq!(seen(layout), [(None, true); 4]);
    assert_every_error_names(layout, folder);
}

#[test]
fn a_drive_that_goes_away_during_a_read_gives_an_error_for_each_type() {
    let (path, layout) = refresh_during_move("drive", "unplugged").unwrap();
    assert_every_type_is_missing(&layout, path.join("drive"));
}

#[test]
fn a_drive_that_comes_back_during_a_read_gives_an_error_for_each_type() {
    let (path, layout) = refresh_during_move("unplugged", "drive").unwrap();
    assert_every_type_is_missing(&layout, path.join("drive"));
}

#[test]
fn a_layout_folder_that_goes_away_during_a_read_gives_an_error_for_each_type() {
    let (path, layout) = refresh_during_move("layout", "moved").unwrap();
    assert_every_type_is_missing(&layout, path.join("layout"));
}

#[test]
fn each_part_that_cannot_be_read_is_named() {
    let (folder, mut layout) = copy_sample().unwrap();
    layout.refresh();
    assert_eq!(unreadable_parts(&layout), []);

    let parts = [
        LayoutPart::Places,
        LayoutPart::Cars,
        LayoutPart::Locomotives,
        LayoutPart::DccRecords,
    ];

    // Each step empties one more file. The server reports a problem for each
    // empty file. The text of the problem names the file.
    for (index, file) in FILES.iter().enumerate() {
        fs::write(folder.path().join("drive").join(file), "").unwrap();
        layout.refresh();
        assert_eq!(unreadable_parts(&layout), parts[..=index]);
    }
}

fn named_files(layout: &OpenLayout) -> Vec<Option<String>> {
    let parts = layout.unreadable_parts().into_iter();
    parts.map(|unreadable| unreadable.file).collect()
}

// Another program can take a moment to save a file. If the server could not
// read a file twice in a row, it names the file.
#[test]
fn a_file_is_named_after_two_failed_reads_in_a_row() {
    for file in FILES {
        let (folder, mut layout) = copy_sample().unwrap();
        let path = folder.path().join("drive").join(file);
        let whole = fs::read(&path).unwrap();
        let name = Path::new(file).file_name().unwrap().to_str().unwrap();
        let named = [Some(name.to_owned())];

        for _ in 0..2 {
            fs::write(&path, "").unwrap();
            layout.refresh();
            assert_eq!(named_files(&layout), [None]);
            layout.refresh();
            assert_eq!(named_files(&layout), named);
            layout.refresh();
            assert_eq!(named_files(&layout), named);

            fs::write(&path, &whole).unwrap();
            layout.refresh();
            assert_eq!(layout.unreadable_parts(), []);
        }
    }
}

// If the settings name another folder, the first failure there does not name
// the file.
#[test]
fn a_new_folder_starts_a_new_count_of_failed_reads() {
    let (folder, mut layout) = copy_sample().unwrap();
    let profile = folder.path();
    fs::write(profile.join("drive").join(FILES[1]), "").unwrap();
    layout.refresh();
    layout.refresh();
    assert_ne!(named_files(&layout), [None]);

    fs::rename(profile.join("drive"), profile.join("other")).unwrap();
    let settings = ON_DRIVE.replace("drive", "other");
    fs::write(profile.join(SETTINGS), settings).unwrap();
    layout.refresh();
    assert_eq!(named_files(&layout), [None]);
}

fn has_older_copy(layout: &OpenLayout) -> Vec<bool> {
    let parts = layout.unreadable_parts().into_iter();
    parts.map(|part| part.has_older_copy).collect()
}

#[test]
fn a_part_that_was_read_before_has_an_older_copy() {
    let (folder, mut layout) = copy_sample().unwrap();
    let path = folder.path().join("drive").join(FILES[3]);
    let whole = fs::read(&path).unwrap();

    fs::write(&path, "").unwrap();
    layout.refresh();
    assert_eq!(has_older_copy(&layout), [false]);

    fs::write(&path, whole).unwrap();
    layout.refresh();
    fs::write(&path, "").unwrap();
    layout.refresh();
    assert_eq!(has_older_copy(&layout), [true]);
}

#[test]
fn a_deleted_file_is_named_but_a_missing_folder_is_not() {
    let (folder, mut layout) = copy_sample().unwrap();
    layout.refresh();

    // These settings name a folder for the roster, and that folder is missing.
    let settings = format!("{ON_DRIVE}\njmri-jmrit-roster.directory=profile:shelf");
    fs::write(folder.path().join(SETTINGS), settings).unwrap();
    fs::remove_file(folder.path().join("drive").join(FILES[1])).unwrap();
    layout.refresh();
    layout.refresh();

    let cars = UnreadablePart {
        part: LayoutPart::Cars,
        file: Some("OperationsCarRoster.xml".to_owned()),
        has_older_copy: true,
    };
    let dcc = UnreadablePart {
        part: LayoutPart::DccRecords,
        file: None,
        has_older_copy: false,
    };
    assert_eq!(layout.unreadable_parts(), [cars, dcc]);
}

#[test]
fn there_is_no_list_without_the_places_the_cars_or_the_locomotives() {
    let parts = [
        LayoutPart::Places,
        LayoutPart::Cars,
        LayoutPart::Locomotives,
    ];

    for (file, part) in FILES.iter().zip(parts) {
        let (folder, mut layout) = copy_sample().unwrap();
        fs::write(folder.path().join("drive").join(file), "").unwrap();
        layout.refresh();
        assert_eq!(count_items(&layout), None);
        assert_eq!(unreadable_parts(&layout), [part]);

        // The drive goes away, and the server still has no list.
        fs::remove_dir_all(folder.path().join("drive")).unwrap();
        layout.refresh();
        assert_eq!(unreadable_parts(&layout), [LayoutPart::Folder]);
        assert_eq!(has_older_copy(&layout), [false]);
    }
}

#[test]
fn one_problem_with_every_part_names_only_the_folder() {
    let (folder, mut layout) = copy_sample().unwrap();
    layout.refresh();

    fs::write(folder.path().join(SETTINGS), "").unwrap();
    layout.refresh();
    assert_eq!(unreadable_parts(&layout), [LayoutPart::Folder]);

    fs::write(folder.path().join(SETTINGS), ON_DRIVE).unwrap();
    fs::remove_dir_all(folder.path().join("drive")).unwrap();
    layout.refresh();
    assert_eq!(unreadable_parts(&layout), [LayoutPart::Folder]);
    assert_eq!(has_older_copy(&layout), [true]);

    let access = LayoutAccess::new(folder.path().to_owned(), vec![]);
    let mut layout = OpenLayout::new(Box::new(EmptyAtFirst(JmriStorage::default())), access);
    fs::create_dir(folder.path().join("drive")).unwrap();
    layout.refresh();
    assert_eq!(unreadable_parts(&layout), [LayoutPart::Folder]);
}

// In this test, someone unplugged the drive with the places, cars, and
// locomotives. The roster is in a different folder.
#[test]
fn a_problem_with_three_parts_names_all_three() {
    let (folder, mut layout) = copy_sample().unwrap();
    let settings = format!("{ON_DRIVE}\njmri-jmrit-roster.directory=profile:shelf");
    fs::write(folder.path().join(SETTINGS), settings).unwrap();
    fs::create_dir(folder.path().join("shelf")).unwrap();
    fs::remove_dir_all(folder.path().join("drive")).unwrap();

    layout.refresh();

    let parts = [
        LayoutPart::Places,
        LayoutPart::Cars,
        LayoutPart::Locomotives,
    ];
    assert_eq!(unreadable_parts(&layout), parts);
}

// At first, the layout has no file for its cars. The server lists only the
// locomotives. Then someone adds a file for the cars, and the server cannot
// read that file. The test checks that the server then has no list.
#[test]
fn a_first_file_of_cars_that_cannot_be_read_takes_the_list_away() {
    let (folder, mut layout) = copy_sample().unwrap();
    let cars = folder.path().join("drive").join(FILES[1]);
    fs::remove_file(&cars).unwrap();
    layout.refresh();
    assert_eq!(count_items(&layout), Some(ALL_ITEMS - 6));

    fs::write(&cars, "").unwrap();
    layout.refresh();
    assert_eq!(count_items(&layout), None);
    assert_eq!(unreadable_parts(&layout), [LayoutPart::Cars]);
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
        let message = error.to_string();
        assert!(message.ends_with("Its drive may not be connected"));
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
    assert_eq!(in_box.details.common.owner, "Sam");
    assert!(in_box.details.out_of_service);

    let in_shop = items.iter().filter(|item| item.shop.is_some());
    let road_numbers: Vec<_> = in_shop
        .map(|item| item.details.common.full_road_number.as_str())
        .collect();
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
        .map(|item| item.details.common.full_road_number.as_str())
        .collect();
    assert_eq!(road_numbers, ["5", "6", "10B", "11", "1701", ""]);
}

#[test]
fn no_locomotive_is_unpaired_until_the_roster_can_be_read() {
    let (_folder, mut good_layout) = copy_sample().unwrap();
    good_layout.refresh();
    let (folder, mut layout) = copy_sample().unwrap();
    let roster = folder.path().join("drive").join(FILES[3]);
    let whole = fs::read(&roster).unwrap();

    fs::write(&roster, &whole[..whole.len() / 2]).unwrap();
    layout.refresh();
    assert_eq!(count_items(&layout), Some(11));
    assert_eq!(count_unpaired(&layout), Some(0));

    fs::write(&roster, &whole).unwrap();
    layout.refresh();
    let items = layout.inventory_items(None);
    assert_eq!(items, good_layout.inventory_items(None));
}

#[test]
fn without_a_roster_file_all_five_locomotives_are_unpaired() {
    let (folder, mut layout) = copy_sample().unwrap();
    fs::remove_file(folder.path().join("drive").join(FILES[3])).unwrap();
    layout.refresh();
    assert!(layout.dcc().has_no_file());
    assert_eq!(count_items(&layout), Some(11));
    assert_eq!(count_unpaired(&layout), Some(5));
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

// In this test, each locomotive has a saved link to its DCC record. The first
// read finds no file for the DCC records. The second read gives an empty list.
// Each later read gives an error.
#[derive(Debug, Default)]
struct ChangingDcc(AtomicUsize);

impl EquipmentStorage for ChangingDcc {
    fn folders(&self, files: &dyn LayoutFiles) -> EquipmentFolders {
        JmriStorage::default().folders(files)
    }

    fn read(&self, files: &dyn LayoutFiles) -> EquipmentResults {
        let mut results = JmriStorage::default().read(files);

        for record in results.locomotives.iter_mut().flatten().flatten() {
            record.dcc_key = Some("d1".to_owned());
        }

        results.dcc = match self.0.fetch_add(1, Ordering::Relaxed) {
            0 => Ok(None),
            1 => Ok(Some(vec![])),
            _ => Err(Arc::new(io::Error::other("the read failed"))),
        };
        results
    }

    fn file_name(&self, records: RecordType, error: &ReadError) -> Option<String> {
        JmriStorage::default().file_name(records, error)
    }
}

#[test]
fn a_locomotive_that_names_a_dcc_record_is_unpaired_only_if_the_records_were_read() {
    let (folder, _) = copy_sample().unwrap();
    let access = LayoutAccess::new(folder.path().to_owned(), vec![]);
    let mut layout = OpenLayout::new(Box::new(ChangingDcc::default()), access);

    for expected in [false, true, false] {
        layout.refresh();
        let items = layout.inventory_items(None).unwrap();
        assert_eq!(items.iter().any(InventoryItem::is_unpaired), expected);
    }
}
