//! These tests open a copy of the sample layout and then change its files. The
//! files are in a folder named `drive`, which stands in for a separate drive.

use std::num::NonZeroU8;
use std::path::Path;
use std::{fs, io};

use dispatchrr_equipment::{CopyForm, LabelCodes, LayoutSettings};
use dispatchrr_server::open_layout::OpenLayout;
use dispatchrr_server_shell::last_good_copy::LastGoodCopy;
use dispatchrr_server_shell::layout_folder::{LayoutFolder, LayoutFolderError};
use tempfile::TempDir;

const SAMPLE: &str = "../model-railroad-records/tests/layouts/sample.jmri";
const SETTINGS: &str = "profile/profile.properties";
const ON_DRIVE: &str = "jmri-implementation.user-files=profile:drive";
const FILES: [&str; 4] = [
    "operations/OperationsLocationRoster.xml",
    "operations/OperationsCarRoster.xml",
    "operations/OperationsEngineRoster.xml",
    "roster.xml",
];

// One pair for each file in FILES. The first value is the number of entries.
// The second is true if the file has an error.
type Seen = [(Option<usize>, bool); 4];
const ALL_GOOD: Seen = [
    (Some(5), false),
    (Some(6), false),
    (Some(5), false),
    (Some(3), false),
];

// The sample layout has 6 cars and 5 locomotives in Operations. The roster has
// 2 more locomotives.
const ALL_ITEMS: usize = 13;

fn copy_sample() -> io::Result<(TempDir, OpenLayout)> {
    let folder = tempfile::tempdir()?;
    let profile = folder.path();
    fs::create_dir_all(profile.join("drive").join("operations"))?;
    fs::create_dir(profile.join("profile"))?;
    fs::write(profile.join(SETTINGS), ON_DRIVE)?;

    for name in FILES {
        fs::copy(
            Path::new(SAMPLE).join(name),
            profile.join("drive").join(name),
        )?;
    }

    let layout = OpenLayout::new(LayoutFolder {
        profile: profile.to_owned(),
        computer: None,
        settings: None,
        home: None,
        program: None,
    });
    Ok((folder, layout))
}

fn entries<T: Default>(
    copy: &LastGoodCopy<T>,
    count: impl Fn(&T) -> usize,
) -> (Option<usize>, bool) {
    (copy.contents().map(count), copy.error().is_some())
}

fn seen(layout: &OpenLayout) -> Seen {
    [
        entries(layout.locations(), Vec::len),
        entries(layout.cars(), |cars| cars.entries.len()),
        entries(layout.locomotives(), |engines| engines.entries.len()),
        entries(layout.roster(), Vec::len),
    ]
}

fn count_items(layout: &OpenLayout) -> Option<usize> {
    layout.inventory_items(None).map(|items| items.len())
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
    assert_eq!(seen(&layout), [(None, false); 4]);
    assert_eq!(count_items(&layout), None);

    for _ in 0..2 {
        fs::rename(&unplugged, &drive).unwrap();
        layout.refresh();
        assert_eq!(seen(&layout), ALL_GOOD);
        assert!(layout.error().is_none());

        fs::rename(&drive, &unplugged).unwrap();
        layout.refresh();
        assert_eq!(seen(&layout), ALL_GOOD);
        assert_eq!(count_items(&layout), Some(ALL_ITEMS));
        assert!(
            matches!(layout.error(), Some(LayoutFolderError::Unreadable(path, _))
            if *path == drive)
        );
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
    expected[3].0 = None;
    assert_eq!(seen(&layout), expected);
    assert_eq!(count_items(&layout), Some(11));
    assert!(layout.error().is_none());

    fs::create_dir(&shelf).unwrap();
    fs::rename(drive.join(FILES[3]), shelf.join(FILES[3])).unwrap();
    layout.refresh();
    assert_eq!(seen(&layout), ALL_GOOD);
    assert!(layout.roster_error().is_none());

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
    assert_eq!(seen(&layout), expected);
    assert!(
        matches!(layout.roster_error(), Some(LayoutFolderError::Unreadable(path, _))
        if *path == shelf)
    );
}

#[test]
fn a_roster_setting_that_cannot_be_used_keeps_the_roster() {
    let (folder, mut layout) = copy_sample().unwrap();
    let settings = format!("{ON_DRIVE}\njmri-jmrit-roster.directory=trains");
    layout.refresh();

    fs::write(folder.path().join(SETTINGS), settings).unwrap();
    layout.refresh();

    assert_eq!(seen(&layout), ALL_GOOD);
    assert!(layout.error().is_none());
    assert!(matches!(
        layout.roster_error(),
        Some(LayoutFolderError::Roster(..))
    ));
}

#[test]
fn the_inventory_list_uses_the_settings() {
    let (_folder, mut layout) = copy_sample().unwrap();
    layout.refresh();
    let settings = LayoutSettings {
        label_codes: LabelCodes::AfterRoadNumber(NonZeroU8::MIN.saturating_add(3)),
        copy_form: CopyForm::Plain,
        locations: [].into(),
        tracks: [].into(),
    };

    let items = layout.inventory_items(Some(&settings)).unwrap();
    assert!(items.iter().all(|item| item.needs_label_code));
}
