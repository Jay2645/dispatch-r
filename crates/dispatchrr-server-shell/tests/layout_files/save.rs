//! Each test saves four files as one change. The expected results come from
//! section 2 of `docs/architecture/0007-saving-changes-to-a-layout.md`.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use dispatchrr_core::PermanentIdMaker;
use dispatchrr_layout_save::{
    FileFingerprint, FileSteps, OldFile, Recovered, SaveJob, SaveStep, clean_up_ended_save,
    end_save, put_extras_back, recover, save,
};
use dispatchrr_server_shell::layout_access::AccessError;
use dispatchrr_server_shell::layout_files::LayoutFiles;
use tempfile::TempDir;

use crate::layout::{FILES, ROSTER, contents, files_of, layout};

const NOTE: &str = "dispatch-r/saving/note.json";

fn job() -> SaveJob {
    SaveJob {
        id: PermanentIdMaker::new(7).make(1_000_000).unwrap(),
        used: Vec::new(),
        steps: FILES
            .map(|(name, old, new)| save_step(name, old, new))
            .to_vec(),
        changes: serde_json::json!(["give a car a new place"]),
    }
}

fn save_step(name: &str, old: Option<&str>, new: Option<&str>) -> SaveStep {
    let old = old.map(|contents| OldFile {
        fingerprint: FileFingerprint::of(contents.as_bytes()),
        copy: backup(name),
        is_kept: false,
    });

    SaveStep {
        path: name.into(),
        old,
        new: new.map(|contents| contents.as_bytes().to_vec()),
    }
}

fn backup(name: &str) -> PathBuf {
    Path::new("dispatch-r/backups").join(Path::new(name).file_name().unwrap())
}

fn after_the_save() -> BTreeMap<PathBuf, String> {
    let mut expected = BTreeMap::from([(ROSTER.into(), "their roster".to_owned())]);

    for (name, old, new) in FILES {
        expected.extend(old.map(|old| (backup(name), old.to_owned())));
        expected.extend(new.map(|new| (name.into(), new.to_owned())));
    }

    expected
}

// Carries out the real steps before the step that a test chooses. Then it acts
// like a program that has stopped. A test can also turn off the swap, because
// some disks and shares cannot swap files.
struct StopsAt {
    files: LayoutFiles,
    can_exchange: bool,
    steps_left: Cell<usize>,
}

impl StopsAt {
    fn step<T>(&self, act: impl FnOnce() -> Result<T, AccessError>) -> Result<T, String> {
        let Some(left) = self.steps_left.get().checked_sub(1) else {
            return Err("the program has stopped".to_owned());
        };
        self.steps_left.set(left);
        act().map_err(|error| error.to_string())
    }
}

impl FileSteps for StopsAt {
    type Error = String;

    fn read(&self, file: &Path) -> Result<Option<Vec<u8>>, String> {
        self.files.read(file).map_err(|error| error.to_string())
    }

    fn list(&self, folder: &Path) -> Result<Option<Vec<PathBuf>>, String> {
        self.files.list(folder).map_err(|error| error.to_string())
    }

    fn write_new(&self, file: &Path, contents: &[u8]) -> Result<(), String> {
        self.step(|| self.files.write_new(file, contents))
    }

    fn exchange(&self, one: &Path, other: &Path) -> Result<bool, String> {
        if !self.can_exchange {
            return Ok(false);
        }

        self.step(|| self.files.exchange(one, other))
    }

    fn move_aside(&self, file: &Path, unused_name: &Path) -> Result<(), String> {
        self.step(|| self.files.move_aside(file, unused_name))
    }

    fn put_at_free_name(&self, file: &Path, name: &Path) -> Result<(), String> {
        self.step(|| self.files.put_at_free_name(file, name))
    }

    fn remove(&self, file: &Path) -> Result<(), String> {
        self.step(|| self.files.remove(file))
    }

    fn write_again(&self, file: &Path, contents: &[u8]) -> Result<(), String> {
        self.step(|| self.files.write_again(file, contents))
    }

    fn flush_folder_of(&self, file: &Path) -> Result<(), String> {
        self.step(|| self.files.flush_folder_of(file))
    }

    fn wait(&self) {}
}

fn stops_at(folder: &TempDir, can_exchange: bool, steps: usize) -> StopsAt {
    StopsAt {
        files: files_of(folder),
        can_exchange,
        steps_left: Cell::new(steps),
    }
}

#[test]
fn a_save_changes_its_own_files_and_leaves_nothing_else_behind() {
    for can_exchange in [true, false] {
        let folder = layout();
        let steps = stops_at(&folder, can_exchange, usize::MAX);
        let left_behind = save(&steps, Path::new(NOTE), &job()).unwrap();
        assert_eq!(left_behind, []);
        assert_eq!(contents(folder.path()), after_the_save());
    }
}

// Section 2 of the record lists these steps for a start after a stop.
//
// TODO: Call these functions when the server starts. Until then, only tests run
// them, and a save that stopped partway would stay unfinished.
fn start_again(folder: &TempDir, can_exchange: bool) {
    let steps = stops_at(folder, can_exchange, usize::MAX);
    let note = Path::new(NOTE);
    let folders = ["dispatch-r", "dispatch-r/records", "dispatch-r/saving"];
    let folders: BTreeSet<_> = folders.iter().map(PathBuf::from).collect();
    put_extras_back(&steps, &folders, note).unwrap();

    if matches!(recover(&steps, note), Ok(Recovered::Finished(_))) {
        return;
    }

    let ended = end_save(&steps, &folders, note).unwrap();
    assert!(ended.changed.is_empty() && ended.unread.is_empty());

    for note in ended.ended.keys() {
        clean_up_ended_save(&steps, note).unwrap();
    }
}

#[test]
fn after_a_stop_at_any_step_every_file_is_old_or_every_file_is_new() {
    for can_exchange in [true, false] {
        let mut old_results = 0;
        let mut new_results = 0;

        for step in 0.. {
            let folder = layout();
            let steps = stops_at(&folder, can_exchange, step);
            let result = save(&steps, Path::new(NOTE), &job());

            if steps.steps_left.get() > 0 {
                result.unwrap();
                break;
            }

            start_again(&folder, can_exchange);
            let found = contents(folder.path());
            assert_eq!(found[Path::new(ROSTER)], "their roster");
            // If the note were still there, the next save could not start.
            assert!(!found.contains_key(Path::new(NOTE)), "step {step}");
            let found = FILES.map(|(name, ..)| found.get(Path::new(name)).map(String::as_str));

            if found == FILES.map(|(_, old, _)| old) {
                old_results += 1;
                continue;
            }

            assert_eq!(found, FILES.map(|(.., new)| new), "stopped at step {step}");
            new_results += 1;
        }

        assert!(old_results > 0 && new_results > 0);
    }
}
