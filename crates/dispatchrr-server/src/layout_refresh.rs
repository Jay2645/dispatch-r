//! While the server runs, this module keeps reading the layout's files. It logs
//! how many records it read. It also logs each new problem and each problem
//! that is over. The module uses a separate thread because a network drive can
//! take a long time to answer.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;
use std::{io, thread};

use dispatchrr_equipment::{LayoutSettings, PlaceLookup};

use crate::open_layout::OpenLayout;

const TIME_BETWEEN_READS: Duration = Duration::from_secs(10);

// The server has already logged these numbers and problems. After each read, it
// logs only what is new.
#[derive(Default)]
struct Logged {
    // The number of records of each type, such as 8 for "cars".
    numbers: BTreeMap<&'static str, usize>,
    problems: BTreeSet<String>,
}

impl Logged {
    // Returns each type of record that has a new number, such as 8 for "cars".
    // If the server cannot read the cars, `self.numbers` keeps the last number
    // of cars.
    fn new_numbers(&mut self, layout: &OpenLayout) -> Vec<(&'static str, usize)> {
        let numbers = [
            ("cars", layout.cars().contents().map(Vec::len)),
            ("locomotives", layout.locomotives().contents().map(Vec::len)),
            ("DCC records", layout.dcc().contents().map(Vec::len)),
        ];
        let mut new = Vec::new();

        for (name, number) in numbers {
            let Some(number) = number else { continue };

            if self.numbers.insert(name, number) != Some(number) {
                new.push((name, number));
            }
        }

        new
    }

    // Returns the old problems that are not in `problems`. Call this before
    // `new_problems`, because that function replaces the old problems.
    fn solved_problems(&self, problems: &BTreeSet<String>) -> Vec<String> {
        self.problems.difference(problems).cloned().collect()
    }

    // Returns the problems that are new since the last call.
    fn new_problems(&mut self, problems: BTreeSet<String>) -> Vec<String> {
        let new = problems.difference(&self.problems).cloned().collect();
        self.problems = problems;
        new
    }
}

/// Starts a thread that reads the layout every ten seconds. If nobody has
/// confirmed the layout's settings yet, pass `None`.
///
/// # Errors
///
/// Returns an error if the thread cannot be started.
pub fn start_refreshing(layout: OpenLayout, settings: Option<LayoutSettings>) -> io::Result<()> {
    let thread = thread::Builder::new().name("layout".to_owned());
    thread.spawn(move || refresh_forever(layout, settings.as_ref()))?;
    Ok(())
}

#[expect(
    clippy::disallowed_methods,
    reason = "another program can change a file at any time, and a network share does not always report the change"
)]
fn refresh_forever(mut layout: OpenLayout, settings: Option<&LayoutSettings>) -> ! {
    let mut logged = Logged::default();

    loop {
        layout.refresh();
        let problems = problems(&layout, settings);

        for problem in logged.solved_problems(&problems) {
            tracing::info!("solved: {problem}");
        }

        for problem in logged.new_problems(problems) {
            tracing::warn!("{problem}");
        }

        for (name, number) in logged.new_numbers(&layout) {
            tracing::info!("read {number} {name}");
        }

        thread::sleep(TIME_BETWEEN_READS);
    }
}

// Lists each reason why the server could not read the places, the cars, the
// locomotives, or the DCC records. Also lists each mistake in `layout.toml`. If
// the same reason applies to the cars and the locomotives, it is listed once.
fn problems(layout: &OpenLayout, settings: Option<&LayoutSettings>) -> BTreeSet<String> {
    let errors = [
        layout.places().error(),
        layout.cars().error(),
        layout.locomotives().error(),
        layout.dcc().error(),
    ];
    let errors = errors.into_iter().flatten().map(ToString::to_string);
    let mistakes = settings.map_or_else(Vec::new, |settings| settings_mistakes(layout, settings));
    errors.chain(mistakes).collect()
}

// Compares `layout.toml` with the layout and lists each mistake. If a person
// deletes a track in another program, the track's ID stays in `layout.toml`.
// The server logs the old ID and keeps running. If the server has not read the
// locations and tracks yet, the list is empty.
fn settings_mistakes(layout: &OpenLayout, settings: &LayoutSettings) -> Vec<String> {
    let Some(places) = layout.places().contents() else {
        return Vec::new();
    };

    settings
        .check_places(&PlaceLookup::new(places))
        .iter()
        .map(|mistake| format!("check layout.toml: {mistake}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use dispatchrr_equipment::{EquipmentFolders, EquipmentResults, EquipmentStorage, LayoutFiles};
    use dispatchrr_equipment_server::read_settings;
    use dispatchrr_jmri_storage::JmriStorage;
    use dispatchrr_server_shell::layout_access::LayoutAccess;

    use super::*;
    use crate::open_layout::MissingFolder;

    const SAMPLE: &str = "../jmri-records/tests/layouts/sample.jmri";
    const CARS: &str = "operations/OperationsCarRoster.xml";

    // The sample layout has 6 cars. This test leaves out the files for the
    // locomotives and the DCC records.
    #[test]
    fn a_number_or_a_problem_is_logged_again_only_if_it_changed() {
        let folder = tempfile::tempdir().unwrap();
        let profile = folder.path().join("layout");
        let unplugged = folder.path().join("unplugged");
        fs::create_dir_all(unplugged.join("operations")).unwrap();
        fs::create_dir(unplugged.join("profile")).unwrap();
        let settings = "jmri-implementation.user-files=profile:";
        fs::write(unplugged.join("profile/profile.properties"), settings).unwrap();
        fs::copy(Path::new(SAMPLE).join(CARS), unplugged.join(CARS)).unwrap();

        let access = LayoutAccess::new(profile.clone(), vec![]);
        let mut layout = OpenLayout::new(Box::new(JmriStorage::default()), access);
        let mut logged = Logged::default();
        let mut read = || {
            layout.refresh();
            let problems = problems(&layout, None);
            let solved = logged.solved_problems(&problems);
            let new = logged.new_problems(problems);
            (solved, new, logged.new_numbers(&layout))
        };
        let missing = MissingFolder(profile.clone()).to_string();
        let numbers = vec![("cars", 6), ("locomotives", 0), ("DCC records", 0)];

        assert_eq!(read(), (vec![], vec![missing.clone()], vec![]));
        assert_eq!(read(), (vec![], vec![], vec![]));

        fs::rename(&unplugged, &profile).unwrap();
        assert_eq!(read(), (vec![missing.clone()], vec![], numbers));

        fs::rename(&profile, &unplugged).unwrap();
        assert_eq!(read(), (vec![], vec![missing.clone()], vec![]));

        fs::rename(&unplugged, &profile).unwrap();
        assert_eq!(read(), (vec![missing], vec![], vec![]));

        let no_cars = "<operations-config><cars/></operations-config>";
        fs::write(profile.join(CARS), no_cars).unwrap();
        assert_eq!(read(), (vec![], vec![], vec![("cars", 0)]));
    }

    #[test]
    fn the_ids_are_not_checked_before_the_places_are_read() {
        let access = LayoutAccess::new(PathBuf::from("missing"), vec![]);
        let mut layout = OpenLayout::new(Box::new(JmriStorage::default()), access);
        layout.refresh();
        let settings = "label_codes = 'none'\ncopy_numbers = 'plain'\n[places.2]";
        let settings = read_settings(settings).unwrap();
        assert_eq!(settings_mistakes(&layout, &settings), Vec::<String>::new());
    }

    // A network drive can take a long time to answer. In this test, the drive
    // never answers.
    #[derive(Debug)]
    struct SilentDrive;

    fn wait_forever() -> ! {
        loop {
            thread::park();
        }
    }

    impl EquipmentStorage for SilentDrive {
        fn folders(&self, _: &dyn LayoutFiles) -> EquipmentFolders {
            wait_forever()
        }

        fn read(&self, _: &dyn LayoutFiles) -> EquipmentResults {
            wait_forever()
        }
    }

    #[test]
    fn the_server_does_not_wait_for_the_first_read() {
        let access = LayoutAccess::new(PathBuf::from("layout"), vec![]);
        let layout = OpenLayout::new(Box::new(SilentDrive), access);
        start_refreshing(layout, None).unwrap();
    }
}
