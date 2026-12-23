//! These tests open a layout from a made-up program. The program keeps one flat
//! list of places and one entry for each locomotive. The entry holds the key of
//! the locomotive's DCC record. If a car has a decoder, the DCC address is in
//! the car's entry.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::{fs, io, str};

use dispatchrr_equipment::{
    Answer, DccRecord, EquipmentAnswers, EquipmentFolders, EquipmentRecord, EquipmentStorage,
    ItemKeys, ItemPlace, LayoutFiles, NamedPlace, Place, Reason, Sides,
};
use dispatchrr_server::open_layout::{MissingFolder, OpenLayout};
use dispatchrr_server_shell::last_good_copy::NoLongerThere;
use dispatchrr_server_shell::layout_access::{AccessError, LayoutAccess};
use tempfile::TempDir;

// Each line has a type, a key, a name, and a place. A car's line ends with its
// DCC address. A locomotive's line ends with the key of its DCC record. Both
// locomotives are named PHW 10. To find the right DCC record, you need the key.
const COLLECTION: &str = "\
place|top|Top shelf||
car|c1|CN 1001|top|
car|c2|CN 79200|top|3
locomotive|e1|PHW 10|top|d2
locomotive|e2|PHW 10|top|d1";
const DECODERS: &str = "\
dcc|d1|PHW 10||
dcc|d2|PHW 10||
dcc|d3|PHW 12||";

type Line = [String; 5];

// The user chooses the folder for the decoder file.
#[derive(Debug)]
struct Collection {
    decoders: PathBuf,
    names_the_folder: bool,
}

impl EquipmentStorage for Collection {
    fn folders(&self, files: &dyn LayoutFiles) -> EquipmentFolders {
        let folder = Some(files.layout_folder().to_owned());
        EquipmentFolders {
            places: folder.clone(),
            cars: folder.clone(),
            locomotives: folder,
            dcc: self.names_the_folder.then(|| self.decoders.clone()),
        }
    }

    fn read(&self, files: &dyn LayoutFiles) -> EquipmentAnswers {
        let collection = read_lines(files, files.layout_folder(), "collection.txt");
        let decoders = read_lines(files, &self.decoders, "decoders.txt");
        EquipmentAnswers {
            places: records(&collection, "place", place),
            cars: records(&collection, "car", car),
            locomotives: records(&collection, "locomotive", locomotive),
            dcc: dcc_records(&collection, &decoders),
        }
    }
}

fn read_lines(files: &dyn LayoutFiles, folder: &Path, name: &str) -> Answer<Vec<Line>> {
    let Some(bytes) = files.read(&folder.join(name))? else {
        return Ok(None);
    };

    let text = str::from_utf8(&bytes).map_err(reason)?;
    let lines = text.lines().map(|line| {
        let parts: Vec<_> = line.split('|').map(str::to_owned).collect();
        let line = parts.try_into().ok();
        line.ok_or_else(|| reason("a line is cut short"))
    });
    lines.collect::<Result<_, _>>().map(Some)
}

fn reason(error: impl Into<Box<dyn Error + Send + Sync>>) -> Reason {
    Arc::new(io::Error::other(error))
}

fn records<T>(lines: &Answer<Vec<Line>>, name: &str, record: fn(&Line) -> T) -> Answer<Vec<T>> {
    let lines = lines.as_ref().map_err(Arc::clone)?;
    Ok(lines.as_ref().map(|lines| {
        let lines = lines.iter().filter(|line| line[0] == name);
        lines.map(record).collect()
    }))
}

// If a car has a decoder, its DCC record gets the key of the car. The addresses
// of the cars are in the collection. If the decoder file is missing or one of
// the files cannot be read, the storage module gives the reason instead of an
// incomplete list. If the collection is missing, the module gives `Ok(None)`.
fn dcc_records(
    collection: &Answer<Vec<Line>>,
    decoders: &Answer<Vec<Line>>,
) -> Answer<Vec<DccRecord>> {
    let Some(collection) = collection.as_ref().map_err(Arc::clone)? else {
        return Ok(None);
    };

    let Some(mut found) = records(decoders, "dcc", dcc)? else {
        return Err(reason("the decoder file is missing"));
    };
    let mut cars = collection.clone();
    cars.retain(|line| line[0] == "car" && !line[4].is_empty());
    found.extend(cars.iter().map(dcc));
    Ok(Some(found))
}

fn place([_, key, name, ..]: &Line) -> Place {
    Place {
        key: key.clone(),
        name: name.clone(),
        inside: None,
        track_type: None,
    }
}

fn equipment([type_name, key, name, place, _]: &Line) -> EquipmentRecord {
    let (road_name, road_number) = name.split_once(' ').unwrap_or_default();
    EquipmentRecord {
        key: key.clone(),
        road_name: road_name.to_owned(),
        road_number: road_number.to_owned(),
        type_name: type_name.clone(),
        dcc_key: None,
        place: Some(place.clone()),
        location_unknown: false,
        out_of_service: false,
        owner: String::new(),
        color: String::new(),
        comment: String::new(),
    }
}

fn car(line: &Line) -> EquipmentRecord {
    let has_decoder = !line[4].is_empty();
    EquipmentRecord {
        dcc_key: has_decoder.then(|| line[1].clone()),
        ..equipment(line)
    }
}

fn locomotive(line: &Line) -> EquipmentRecord {
    EquipmentRecord {
        dcc_key: Some(line[4].clone()),
        ..equipment(line)
    }
}

fn dcc([_, key, name, ..]: &Line) -> DccRecord {
    let (road_name, road_number) = name.split_once(' ').unwrap_or_default();
    DccRecord {
        key: key.clone(),
        road_name: road_name.to_owned(),
        road_number: road_number.to_owned(),
        owner: String::new(),
        comment: String::new(),
    }
}

// Makes two folders side by side. The layout goes in one folder and the decoder
// file goes in the other.
fn make_layout() -> io::Result<TempDir> {
    let folder = tempfile::tempdir()?;

    for (name, file, contents) in [
        ("layout", "collection.txt", COLLECTION),
        ("decoders", "decoders.txt", DECODERS),
    ] {
        fs::create_dir(folder.path().join(name))?;
        fs::write(folder.path().join(name).join(file), contents)?;
    }

    Ok(folder)
}

fn open(folder: &Path, names_the_folder: bool) -> OpenLayout {
    let storage = Collection {
        decoders: folder.join("decoders"),
        names_the_folder,
    };
    let access = LayoutAccess::new(folder.join("layout"), vec![]);
    let mut layout = OpenLayout::new(Box::new(storage), access, &[].into());
    layout.refresh();
    layout
}

fn keys(layout: &OpenLayout) -> Option<Vec<ItemKeys>> {
    let items = layout.inventory_items(None)?;
    Some(items.into_iter().map(|item| item.keys).collect())
}

fn plain_car() -> ItemKeys {
    ItemKeys::Car(Sides::Equipment("c1".to_owned()))
}

fn both(equipment: &str, dcc: &str) -> ItemKeys {
    let (equipment, dcc) = (equipment.to_owned(), dcc.to_owned());
    ItemKeys::Locomotive(Sides::Both { equipment, dcc })
}

fn dcc_not_read(equipment: &str, dcc: &str) -> ItemKeys {
    let (equipment, dcc) = (equipment.to_owned(), dcc.to_owned());
    ItemKeys::Locomotive(Sides::DccNotRead { equipment, dcc })
}

fn all_keys() -> Vec<ItemKeys> {
    let (equipment, dcc) = ("c2".to_owned(), "c2".to_owned());
    vec![
        plain_car(),
        ItemKeys::Car(Sides::Both { equipment, dcc }),
        both("e1", "d2"),
        both("e2", "d1"),
        ItemKeys::Locomotive(Sides::Dcc("d3".to_owned())),
    ]
}

fn keys_without_dcc() -> Vec<ItemKeys> {
    let (equipment, dcc) = ("c2".to_owned(), "c2".to_owned());
    vec![
        plain_car(),
        ItemKeys::Car(Sides::DccNotRead { equipment, dcc }),
        dcc_not_read("e1", "d2"),
        dcc_not_read("e2", "d1"),
    ]
}

#[test]
fn each_item_gets_the_dcc_record_that_its_entry_names() {
    let folder = make_layout().unwrap();
    let layout = open(folder.path(), true);
    assert_eq!(keys(&layout), Some(all_keys()));

    let top_shelf = ItemPlace {
        place: NamedPlace {
            key: "top".to_owned(),
            name: "Top shelf".to_owned(),
        },
        inside: vec![],
    };
    let items = layout.inventory_items(None).unwrap();
    assert_eq!(items[0].place, Some(top_shelf));
}

// The car c2 and its DCC record share a key. The test also has a locomotive
// with the key c2. Its DCC record has a different key.
#[test]
fn a_car_and_a_locomotive_with_one_key_keep_their_own_dcc_records() {
    let folder = make_layout().unwrap();
    let collection = format!("{COLLECTION}\nlocomotive|c2|PHW 12|top|d3");
    fs::write(folder.path().join("layout/collection.txt"), collection).unwrap();
    let layout = open(folder.path(), true);

    let mut expected = all_keys();
    expected[4] = both("c2", "d3");
    assert_eq!(keys(&layout), Some(expected));
}

#[test]
fn decoders_that_cannot_be_read_leave_the_other_records() {
    let folder = make_layout().unwrap();
    let file = folder.path().join("decoders/decoders.txt");
    fs::write(&file, &DECODERS[..DECODERS.len() - 1]).unwrap();
    let mut layout = open(folder.path(), true);
    assert_eq!(keys(&layout), Some(keys_without_dcc()));
    let error = layout.dcc().error().unwrap();
    assert_eq!(error.to_string(), "a line is cut short");

    fs::write(&file, DECODERS).unwrap();
    layout.refresh();
    assert_eq!(keys(&layout), Some(all_keys()));
}

// The server read the decoder file once, before the locomotive was added. The
// new DCC record was not in the file yet.
#[test]
fn a_locomotive_added_while_decoders_cannot_be_read_waits_for_its_dcc_record() {
    let folder = make_layout().unwrap();
    let mut layout = open(folder.path(), true);
    let added = format!("{COLLECTION}\nlocomotive|e3|PHW 14|top|d4");
    fs::write(folder.path().join("layout/collection.txt"), added).unwrap();
    fs::write(folder.path().join("decoders/decoders.txt"), "dcc|d1").unwrap();

    layout.refresh();
    let mut expected = all_keys();
    expected.insert(4, dcc_not_read("e3", "d4"));
    assert_eq!(keys(&layout), Some(expected));
}

#[test]
fn a_folder_that_the_storage_module_did_not_name_is_not_opened() {
    let folder = make_layout().unwrap();
    let layout = open(folder.path(), false);

    let error = layout.dcc().error().unwrap().downcast_ref();
    let file = folder.path().join("decoders/decoders.txt");
    assert!(matches!(error, Some(AccessError::Outside(path)) if *path == file));
    assert_eq!(layout.dcc().contents(), None);
    assert!(layout.cars().error().is_none());
}

#[test]
fn a_program_without_a_file_has_no_records_of_that_type() {
    let folder = make_layout().unwrap();
    let collection = folder.path().join("layout/collection.txt");
    fs::remove_file(&collection).unwrap();
    let mut layout = open(folder.path(), true);
    assert_eq!(layout.cars().contents(), Some(&vec![]));
    assert!(layout.cars().error().is_none());

    fs::write(&collection, COLLECTION).unwrap();
    layout.refresh();
    fs::remove_file(&collection).unwrap();
    layout.refresh();
    assert_eq!(keys(&layout), Some(all_keys()));
    assert!(layout.cars().error().unwrap().is::<NoLongerThere>());
}

#[test]
fn a_missing_decoders_file_is_an_error_and_not_an_empty_list() {
    let folder = make_layout().unwrap();
    let file = folder.path().join("decoders/decoders.txt");
    fs::remove_file(&file).unwrap();
    let mut layout = open(folder.path(), true);
    assert_eq!(keys(&layout), Some(keys_without_dcc()));
    let error = layout.dcc().error().unwrap();
    assert_eq!(error.to_string(), "the decoder file is missing");

    fs::write(&file, DECODERS).unwrap();
    layout.refresh();
    fs::remove_file(&file).unwrap();
    layout.refresh();
    assert_eq!(keys(&layout), Some(all_keys()));
}

// The file is there, but it has no lines for cars or locomotives.
#[test]
fn a_type_with_no_lines_in_the_file_is_an_empty_list() {
    let folder = make_layout().unwrap();
    let collection = folder.path().join("layout/collection.txt");
    fs::write(collection, "place|top|Top shelf||").unwrap();

    let layout = open(folder.path(), true);

    assert_eq!(layout.cars().contents(), Some(&vec![]));
    assert_eq!(layout.locomotives().contents(), Some(&vec![]));
    assert!(layout.cars().error().is_none());
}

#[test]
fn a_drive_that_goes_away_keeps_the_records() {
    let folder = make_layout().unwrap();
    let mut layout = open(folder.path(), true);
    let drive = folder.path().join("layout");
    fs::rename(&drive, folder.path().join("unplugged")).unwrap();

    layout.refresh();
    assert_eq!(keys(&layout), Some(all_keys()));
    let error = layout.cars().error().unwrap().downcast_ref();
    assert_eq!(error, Some(&MissingFolder(drive)));
}

// The made-up storage module does not check its folders. If the collection is
// missing, the module gives `Ok(None)`. `OpenLayout` checks each folder that
// the module names.
#[test]
fn a_drive_that_is_missing_at_the_start_gives_an_error_and_not_an_empty_list() {
    let folder = make_layout().unwrap();
    let drive = folder.path().join("layout");
    fs::rename(&drive, folder.path().join("unplugged")).unwrap();
    let layout = open(folder.path(), true);

    let error = layout.cars().error().unwrap();
    let message = format!(
        "{} is missing. Its drive may not be connected",
        drive.display()
    );
    assert_eq!(error.to_string(), message);
    assert_eq!(error.downcast_ref(), Some(&MissingFolder(drive)));
    assert_eq!(layout.cars().contents(), None);
    assert_eq!(keys(&layout), None);
}

#[test]
fn a_folder_that_cannot_be_read_gives_its_error_to_its_type() {
    let folder = make_layout().unwrap();
    let decoders = folder.path().join("decoders");
    fs::remove_dir_all(&decoders).unwrap();
    fs::write(&decoders, "").unwrap();
    let layout = open(folder.path(), true);

    let error = layout.dcc().error().unwrap().downcast_ref();
    assert!(matches!(error, Some(AccessError::Unreadable(path, _)) if *path == decoders));
    assert!(layout.cars().error().is_none());
}

// This storage module tries to open the decoders folder before it names any
// folder. The list `worked` has one entry for each try.
#[derive(Debug)]
struct OpensDecodersFirst {
    program: Collection,
    worked: Arc<Mutex<Vec<bool>>>,
}

impl EquipmentStorage for OpensDecodersFirst {
    fn folders(&self, files: &dyn LayoutFiles) -> EquipmentFolders {
        let opened = files.list(&self.program.decoders);

        if let Ok(mut worked) = self.worked.lock() {
            worked.push(opened.is_ok());
        }

        self.program.folders(files)
    }

    fn read(&self, files: &dyn LayoutFiles) -> EquipmentAnswers {
        self.program.read(files)
    }
}

// The first refresh lets the storage module open the decoders folder. The
// module must lose that access before the second refresh asks for its folders.
#[test]
fn the_folders_that_an_earlier_refresh_named_are_closed_again() {
    let folder = make_layout().unwrap();
    let worked = Arc::new(Mutex::new(Vec::new()));
    let storage = OpensDecodersFirst {
        program: Collection {
            decoders: folder.path().join("decoders"),
            names_the_folder: true,
        },
        worked: Arc::clone(&worked),
    };
    let access = LayoutAccess::new(folder.path().join("layout"), vec![]);
    let mut layout = OpenLayout::new(Box::new(storage), access, &[].into());

    layout.refresh();
    layout.refresh();

    assert_eq!(*worked.lock().unwrap(), [false, false]);
    assert!(layout.dcc().error().is_none());
}
