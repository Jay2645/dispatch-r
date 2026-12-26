//! These tests open a layout from a made-up program. The program keeps one flat
//! list of places. Each type of record has its own file in its own folder. A
//! locomotive's entry holds either the key of a DCC record or a DCC address. A
//! car's entry can hold only a DCC address.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{fmt, fs, io, str};

use dispatchrr_equipment::{
    CommonDetails, DccRecord, EquipmentFolders, EquipmentRecord, EquipmentResults,
    EquipmentStorage, ItemKeys, ItemPlace, LayoutFiles, ModelDetails, NamedPlace, Place, ReadError,
    ReadResult, RecordKeys, RecordType,
};
use dispatchrr_inventory::LayoutPart;
use dispatchrr_server::open_layout::{MissingFolder, OpenLayout};
use dispatchrr_server_shell::last_good_copy::NoLongerThere;
use dispatchrr_server_shell::layout_access::{AccessError, LayoutAccess};
use tempfile::TempDir;

// Each line has a type, a key, a name, and a place. A car's line ends with its
// DCC address. A locomotive's line ends with a key such as d2 or a DCC address
// such as 7. The key points to a line in the decoder file. The locomotives e1
// and e2 have the same name. The server can tell their DCC records apart only
// by the key.
const PLACES: &str = "place|top|Top shelf||";
const CARS: &str = "\
car|c1|CN 1001|top|
car|c2|CN 79200|top|3";
const LOCOMOTIVES: &str = "\
locomotive|e1|PHW 10|top|d2
locomotive|e2|PHW 10|top|d1
locomotive|e4|PHW 11|top|7";
const DECODERS: &str = "\
dcc|d1|PHW 10||
dcc|d2|PHW 10||
dcc|d3|PHW 12||";

type Line = [String; 5];

// The places are in the layout's folder. The cars, the locomotives, and the
// decoders each have a folder next to it.
#[derive(Debug)]
struct Collection {
    root: PathBuf,
}

impl EquipmentStorage for Collection {
    fn folders(&self, files: &dyn LayoutFiles) -> EquipmentFolders {
        EquipmentFolders {
            places: Some(files.layout_folder().to_owned()),
            cars: Some(self.root.join("cars")),
            locomotives: Some(self.root.join("locomotives")),
            dcc: Some(self.root.join("decoders")),
        }
    }

    fn read(&self, files: &dyn LayoutFiles) -> EquipmentResults {
        let decoders = read_lines(files, &self.root.join("decoders"), "decoders.txt");
        let places = read_lines(files, files.layout_folder(), "places.txt");
        let cars = read_lines(files, &self.root.join("cars"), "cars.txt");
        let locomotives = read_lines(files, &self.root.join("locomotives"), "locomotives.txt");
        EquipmentResults {
            places: records(&places, place),
            cars: records(&cars, car),
            locomotives: records(&locomotives, locomotive),
            dcc: dcc_records(&decoders, &cars, &locomotives),
        }
    }

    // The DCC records come from three files, so the error names the file.
    fn file_name(&self, records: RecordType, error: &ReadError) -> Option<String> {
        if let Some(DamagedLines(file)) = error.downcast_ref() {
            return Some(file.clone());
        }

        let name = match records {
            RecordType::Place => "places.txt",
            RecordType::Car => "cars.txt",
            RecordType::Locomotive => "locomotives.txt",
            RecordType::Dcc => return None,
        };

        Some(name.to_owned())
    }
}

fn read_lines(files: &dyn LayoutFiles, folder: &Path, name: &str) -> ReadResult<Vec<Line>> {
    let Some(bytes) = files.read(&folder.join(name))? else {
        return Ok(None);
    };

    let text = str::from_utf8(&bytes).map_err(reason)?;
    let lines = text.lines().map(|line| {
        let parts: Vec<_> = line.split('|').map(str::to_owned).collect();
        let line = parts.try_into().ok();
        line.ok_or_else(|| Arc::new(DamagedLines(name.to_owned())) as ReadError)
    });
    lines.collect::<Result<_, _>>().map(Some)
}

// A line of this file is cut short.
#[derive(Debug)]
struct DamagedLines(String);

impl fmt::Display for DamagedLines {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a line is cut short")
    }
}

impl Error for DamagedLines {}

fn reason(error: impl Into<Box<dyn Error + Send + Sync>>) -> ReadError {
    Arc::new(io::Error::other(error))
}

fn records<T>(lines: &ReadResult<Vec<Line>>, record: fn(&Line) -> T) -> ReadResult<Vec<T>> {
    let lines = lines.as_ref().map_err(Arc::clone)?;
    Ok(lines
        .as_ref()
        .map(|lines| lines.iter().map(record).collect()))
}

// Some DCC records come from the decoder file. The others are made from the DCC
// addresses of the cars and locomotives. The made-up program always makes the
// decoder file, the cars file, and the locomotives file. If one of them is
// missing or cannot be read, the module returns an error.
fn dcc_records(
    decoders: &ReadResult<Vec<Line>>,
    cars: &ReadResult<Vec<Line>>,
    locomotives: &ReadResult<Vec<Line>>,
) -> ReadResult<Vec<DccRecord>> {
    let decoders = required(decoders, "decoders.txt")?;
    let cars = required(cars, "cars.txt")?;
    let locomotives = required(locomotives, "locomotives.txt")?;

    let from_file = decoders.iter().map(dcc);
    let from_addresses = cars.iter().chain(locomotives).filter_map(dcc_from_address);
    Ok(Some(from_file.chain(from_addresses).collect()))
}

fn required<'a>(lines: &'a ReadResult<Vec<Line>>, file: &str) -> Result<&'a [Line], ReadError> {
    let lines = lines.as_ref().map_err(Arc::clone)?;
    let missing = || reason(format!("{file} is missing"));
    lines.as_deref().ok_or_else(missing)
}

// Returns the key of the DCC record that is made from an entry's DCC address.
// The car c2 gets the key `car:c2`. The locomotive c2 gets the key
// `locomotive:c2`.
fn address_key([type_name, key, _, _, address]: &Line) -> Option<String> {
    let has_address = address.parse::<u16>().is_ok();
    has_address.then(|| format!("{type_name}:{key}"))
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
        dcc_key: None,
        place: Some(place.clone()),
        details: ModelDetails {
            common: CommonDetails {
                road_name: road_name.to_owned(),
                full_road_number: road_number.to_owned(),
                ..CommonDetails::default()
            },
            type_name: type_name.clone(),
            ..ModelDetails::default()
        },
    }
}

fn car(line: &Line) -> EquipmentRecord {
    EquipmentRecord {
        dcc_key: address_key(line),
        ..equipment(line)
    }
}

fn locomotive(line: &Line) -> EquipmentRecord {
    EquipmentRecord {
        dcc_key: address_key(line).or_else(|| Some(line[4].clone())),
        ..equipment(line)
    }
}

fn dcc([_, key, name, ..]: &Line) -> DccRecord {
    let (road_name, road_number) = name.split_once(' ').unwrap_or_default();
    DccRecord {
        key: key.clone(),
        common: CommonDetails {
            road_name: road_name.to_owned(),
            full_road_number: road_number.to_owned(),
            ..CommonDetails::default()
        },
    }
}

fn dcc_from_address(line: &Line) -> Option<DccRecord> {
    let key = address_key(line)?;
    Some(DccRecord { key, ..dcc(line) })
}

// Makes four folders side by side. The layout's folder has the places. The
// other folders have the cars, the locomotives, and the decoders.
fn make_layout() -> io::Result<TempDir> {
    let folder = tempfile::tempdir()?;

    for (name, file, contents) in [
        ("layout", "places.txt", PLACES),
        ("cars", "cars.txt", CARS),
        ("locomotives", "locomotives.txt", LOCOMOTIVES),
        ("decoders", "decoders.txt", DECODERS),
    ] {
        fs::create_dir(folder.path().join(name))?;
        fs::write(folder.path().join(name).join(file), contents)?;
    }

    Ok(folder)
}

fn collection(folder: &Path) -> Collection {
    Collection {
        root: folder.to_owned(),
    }
}

fn open_with(folder: &Path, storage: impl EquipmentStorage + 'static) -> OpenLayout {
    let access = LayoutAccess::new(folder.join("layout"), vec![]);
    let mut layout = OpenLayout::new(Box::new(storage), access);
    layout.refresh();
    layout
}

fn open(folder: &Path) -> OpenLayout {
    open_with(folder, collection(folder))
}

// Returns each item's keys and its `dcc_unreadable` field.
fn keys_and_unreadable(layout: &OpenLayout) -> Option<Vec<(ItemKeys, bool)>> {
    let items = layout.inventory_items(None)?;
    Some(
        items
            .into_iter()
            .map(|item| (item.keys, item.dcc_unreadable))
            .collect(),
    )
}

fn plain_car() -> ItemKeys {
    ItemKeys::Car(RecordKeys::Equipment("c1".to_owned()))
}

fn car_with_dcc(equipment: &str, dcc: &str) -> ItemKeys {
    let (equipment, dcc) = (equipment.to_owned(), dcc.to_owned());
    ItemKeys::Car(RecordKeys::EquipmentAndDcc { equipment, dcc })
}

fn locomotive_with_dcc(equipment: &str, dcc: &str) -> ItemKeys {
    let (equipment, dcc) = (equipment.to_owned(), dcc.to_owned());
    ItemKeys::Locomotive(RecordKeys::EquipmentAndDcc { equipment, dcc })
}

// If the server read every DCC record, it lists these items. The field
// `dcc_unreadable` is false for each item.
fn readable() -> Vec<(ItemKeys, bool)> {
    let keys = [
        plain_car(),
        car_with_dcc("c2", "car:c2"),
        locomotive_with_dcc("e1", "d2"),
        locomotive_with_dcc("e2", "d1"),
        locomotive_with_dcc("e4", "locomotive:e4"),
        ItemKeys::Locomotive(RecordKeys::Dcc("d3".to_owned())),
    ];
    keys.map(|keys| (keys, false)).into()
}

// If the server never read the DCC records, it lists these items. The list
// leaves out the locomotive that has only a DCC record. If an item names a DCC
// record, the field `dcc_unreadable` is true.
fn unreadable() -> Vec<(ItemKeys, bool)> {
    let linked = [
        car_with_dcc("c2", "car:c2"),
        locomotive_with_dcc("e1", "d2"),
        locomotive_with_dcc("e2", "d1"),
        locomotive_with_dcc("e4", "locomotive:e4"),
    ];
    let linked = linked.map(|keys| (keys, true));
    [(plain_car(), false)].into_iter().chain(linked).collect()
}

#[test]
fn each_item_gets_the_dcc_record_that_its_entry_names() {
    let folder = make_layout().unwrap();
    let layout = open(folder.path());
    assert_eq!(keys_and_unreadable(&layout), Some(readable()));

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

// The car c2 and the locomotive c2 both have a DCC address. No other entry has
// the road number of this locomotive.
#[test]
fn a_car_and_a_locomotive_with_the_same_key_keep_their_own_dcc_records() {
    let folder = make_layout().unwrap();
    let locomotives = format!("{LOCOMOTIVES}\nlocomotive|c2|PHW 15|top|5");
    fs::write(
        folder.path().join("locomotives/locomotives.txt"),
        locomotives,
    )
    .unwrap();
    let layout = open(folder.path());

    let mut expected = readable();
    expected.insert(5, (locomotive_with_dcc("c2", "locomotive:c2"), false));
    assert_eq!(keys_and_unreadable(&layout), Some(expected));
}

#[test]
fn the_other_records_are_still_read_if_the_decoder_file_cannot_be_read() {
    let folder = make_layout().unwrap();
    let file = folder.path().join("decoders/decoders.txt");
    fs::write(&file, &DECODERS[..DECODERS.len() - 1]).unwrap();
    let mut layout = open(folder.path());
    assert_eq!(keys_and_unreadable(&layout), Some(unreadable()));
    let error = layout.dcc().error().unwrap();
    assert_eq!(error.to_string(), "a line is cut short");

    fs::write(&file, DECODERS).unwrap();
    layout.refresh();
    assert_eq!(keys_and_unreadable(&layout), Some(readable()));
}

// The DCC records come from three files. If two files fail one after the other,
// each file failed only once.
#[test]
fn a_type_with_several_files_names_the_file_that_failed_twice() {
    let folder = make_layout().unwrap();
    let mut layout = open(folder.path());
    let cars = folder.path().join("cars/cars.txt");
    let decoders = folder.path().join("decoders/decoders.txt");
    let dcc_file = |layout: &OpenLayout| {
        let mut parts = layout.unreadable_parts().into_iter();
        let dcc = parts.find(|unreadable| unreadable.part == LayoutPart::DccRecords);
        dcc.and_then(|unreadable| unreadable.file)
    };

    fs::write(&decoders, "decoder|d1").unwrap();
    layout.refresh();
    assert_eq!(dcc_file(&layout), None);

    fs::write(&decoders, DECODERS).unwrap();
    fs::write(&cars, "car|c1").unwrap();
    layout.refresh();
    assert_eq!(dcc_file(&layout), None);

    layout.refresh();
    assert_eq!(dcc_file(&layout), Some("cars.txt".to_owned()));
}

// The server read the decoder file once, before the locomotive was added. The
// new DCC record was not in the file yet.
#[test]
fn a_locomotive_added_while_decoders_cannot_be_read_waits_for_its_dcc_record() {
    let folder = make_layout().unwrap();
    let mut layout = open(folder.path());
    let added = format!("{LOCOMOTIVES}\nlocomotive|e3|PHW 14|top|d4");
    fs::write(folder.path().join("locomotives/locomotives.txt"), added).unwrap();
    fs::write(folder.path().join("decoders/decoders.txt"), "dcc|d1").unwrap();

    layout.refresh();
    let mut expected = readable();
    expected.insert(5, (locomotive_with_dcc("e3", "d4"), true));
    assert_eq!(keys_and_unreadable(&layout), Some(expected));
}

// This storage module does not name the folder for the DCC records.
#[derive(Debug)]
struct WithoutDccFolder(Collection);

impl EquipmentStorage for WithoutDccFolder {
    fn folders(&self, files: &dyn LayoutFiles) -> EquipmentFolders {
        EquipmentFolders {
            dcc: None,
            ..self.0.folders(files)
        }
    }

    fn read(&self, files: &dyn LayoutFiles) -> EquipmentResults {
        self.0.read(files)
    }

    fn file_name(&self, records: RecordType, error: &ReadError) -> Option<String> {
        self.0.file_name(records, error)
    }
}

#[test]
fn a_folder_that_the_storage_module_did_not_name_is_not_opened() {
    let folder = make_layout().unwrap();
    let layout = open_with(folder.path(), WithoutDccFolder(collection(folder.path())));

    let error = layout.dcc().error().unwrap().downcast_ref();
    let file = folder.path().join("decoders/decoders.txt");
    assert!(matches!(error, Some(AccessError::Outside(path)) if *path == file));
    assert_eq!(layout.dcc().contents(), None);
    assert!(layout.cars().error().is_none());
}

// When the server asks this storage module for the DCC records, the module
// returns `Ok(None)`. The module still gives the server the keys of four DCC
// records. A car uses one of them, and locomotives use the other three. The
// server cannot look up those keys.
#[derive(Debug)]
struct WithoutDcc(Collection);

impl EquipmentStorage for WithoutDcc {
    fn folders(&self, files: &dyn LayoutFiles) -> EquipmentFolders {
        self.0.folders(files)
    }

    fn read(&self, files: &dyn LayoutFiles) -> EquipmentResults {
        EquipmentResults {
            dcc: Ok(None),
            ..self.0.read(files)
        }
    }

    fn file_name(&self, records: RecordType, error: &ReadError) -> Option<String> {
        self.0.file_name(records, error)
    }
}

#[test]
fn dcc_records_that_were_never_read_are_not_treated_as_deleted() {
    let folder = make_layout().unwrap();
    let layout = open_with(folder.path(), WithoutDcc(collection(folder.path())));

    assert_eq!(layout.dcc().contents(), Some(&vec![]));
    assert!(layout.dcc().error().is_none());
    assert_eq!(keys_and_unreadable(&layout), Some(unreadable()));
}

// This test checks only the list of cars. Without the cars file, the DCC
// records have an error too, because the module makes some of them from that
// file.
#[test]
fn a_missing_cars_file_is_an_error_only_if_it_was_read_before() {
    let folder = make_layout().unwrap();
    let cars = folder.path().join("cars/cars.txt");
    fs::remove_file(&cars).unwrap();
    let mut layout = open(folder.path());
    assert_eq!(layout.cars().contents(), Some(&vec![]));
    assert!(layout.cars().error().is_none());

    fs::write(&cars, CARS).unwrap();
    layout.refresh();
    fs::remove_file(&cars).unwrap();
    layout.refresh();
    assert_eq!(keys_and_unreadable(&layout), Some(readable()));
    assert!(layout.cars().error().unwrap().is::<NoLongerThere>());
}

#[test]
fn a_missing_decoders_file_is_an_error_and_not_an_empty_list() {
    let folder = make_layout().unwrap();
    let file = folder.path().join("decoders/decoders.txt");
    fs::remove_file(&file).unwrap();
    let mut layout = open(folder.path());
    assert_eq!(keys_and_unreadable(&layout), Some(unreadable()));
    let error = layout.dcc().error().unwrap();
    assert_eq!(error.to_string(), "decoders.txt is missing");

    fs::write(&file, DECODERS).unwrap();
    layout.refresh();
    fs::remove_file(&file).unwrap();
    layout.refresh();
    assert_eq!(keys_and_unreadable(&layout), Some(readable()));
}

#[test]
fn a_type_with_no_lines_in_the_file_is_an_empty_list() {
    let folder = make_layout().unwrap();
    fs::write(folder.path().join("cars/cars.txt"), "").unwrap();
    fs::write(folder.path().join("locomotives/locomotives.txt"), "").unwrap();

    let layout = open(folder.path());

    assert_eq!(layout.cars().contents(), Some(&vec![]));
    assert_eq!(layout.locomotives().contents(), Some(&vec![]));
    assert!(layout.cars().error().is_none());
    assert!(!layout.cars().has_no_file());
    assert!(!layout.locomotives().has_no_file());
}

#[test]
fn the_last_records_stay_if_their_drive_goes_away() {
    let folder = make_layout().unwrap();
    let mut layout = open(folder.path());
    let drive = folder.path().join("cars");
    fs::rename(&drive, folder.path().join("unplugged")).unwrap();

    layout.refresh();
    assert_eq!(keys_and_unreadable(&layout), Some(readable()));
    let error = layout.cars().error().unwrap().downcast_ref();
    assert_eq!(error, Some(&MissingFolder(drive)));
    assert!(layout.places().error().is_none());
    assert!(layout.locomotives().error().is_none());

    // After a restart, the server has no older cars that it can show.
    let restarted = open(folder.path());
    assert_eq!(keys_and_unreadable(&restarted), None);
}

// This storage module is for a program that never keeps places. The module
// names no folder for the places and gives an empty list.
#[derive(Debug)]
struct WithoutPlaces(Collection);

impl EquipmentStorage for WithoutPlaces {
    fn folders(&self, files: &dyn LayoutFiles) -> EquipmentFolders {
        EquipmentFolders {
            places: None,
            ..self.0.folders(files)
        }
    }

    fn read(&self, files: &dyn LayoutFiles) -> EquipmentResults {
        EquipmentResults {
            places: Ok(Some(vec![])),
            ..self.0.read(files)
        }
    }

    fn file_name(&self, records: RecordType, error: &ReadError) -> Option<String> {
        self.0.file_name(records, error)
    }
}

#[test]
fn a_program_that_keeps_no_places_gives_an_empty_list() {
    let folder = make_layout().unwrap();
    let layout = open_with(folder.path(), WithoutPlaces(collection(folder.path())));

    assert_eq!(layout.places().contents(), Some(&vec![]));
    assert!(layout.places().error().is_none());
    assert_eq!(keys_and_unreadable(&layout), Some(readable()));
}
