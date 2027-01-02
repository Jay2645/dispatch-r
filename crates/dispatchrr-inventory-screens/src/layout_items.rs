//! Downloads the layout's cars and locomotives. If a person needs to know
//! something about the download, this module picks the message.

use std::time::Duration;

use dioxus::CapturedError;
use dioxus::core::anyhow;
use dioxus::prelude::*;
use dispatchrr_inventory::{ItemList, ItemSearch, LayoutPart, UnreadablePart};
use dispatchrr_web_shell::browser::{Answer, Download, warn};
use dispatchrr_web_shell::requests::{RequestTimes, within};
use dispatchrr_web_shell::words::DateAndTime;
use futures_timer::Delay;

use crate::type_text::type_names;

const ADDRESS: &str = "/api/v0/equipment/items";

// The browser needs a moment to draw a new list. If the page prepared the
// search at once, the person would see the list later.
const DRAWING_TIME: Duration = Duration::from_millis(100);

// These are HTTP statuses. The server sends 503 while it reads the layout for
// the first time.
const OK: u16 = 200;
const STILL_READING: u16 = 503;

/// Holds the cars and locomotives that the page got from the server. If the
/// page's root component shares it as a [Dioxus](https://dioxuslabs.com/)
/// context, the list lasts while the page is open.
///
/// TODO: Save the list on the device. A person can then find a car after they
/// open the page without a connection.
#[derive(Debug, Clone, Copy)]
pub struct LayoutItems {
    download: Download,
    pub(crate) date_and_time: DateAndTime,
    times: RequestTimes,
    pub(crate) list: Signal<ItemSearch>,
    /// This text is in the search box.
    pub(crate) typed: Signal<String>,
    held: Signal<Option<HeldList>>,
    status: Signal<Status>,
}

#[derive(Debug, Clone)]
struct HeldList {
    etag: Option<String>,
    // The server confirmed the list at this time.
    time: f64,
    // The server could not read these files when it sent the list.
    damaged: Vec<DamagedFile>,
}

/// The server could not read this file twice in a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DamagedFile {
    /// The name of the file, such as `cars.txt`.
    pub(crate) name: String,
    pub(crate) part: LayoutPart,
    /// If this is true, the screen shows older records from the file. If it is
    /// false, the records are missing.
    pub(crate) shows_older_records: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Status {
    // The page waits for the first answer since a person opened it.
    Waiting,
    // The server is still reading the layout for the first time.
    StillReading,
    Newest,
    // The server has no list, because it cannot open the layout's folder.
    NoFolder,
    // The server has no list. It cannot read the files that are named here.
    DamagedFiles(Vec<DamagedFile>),
    // The server has no list for another reason, or the page cannot use the
    // answer.
    NoList,
    NoAnswer,
}

/// The page shows one of these messages if there is a problem with the list or
/// if the list is on its way.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Notice {
    GettingList,
    CannotDownload,
    /// The screen shows a list, but the server does not answer now.
    NoConnection(OldList),
    /// The screen shows a list, but the server answers without a list.
    NoNewerList(OldList),
    NoFolder,
    /// The server cannot read these files.
    DamagedFiles(Vec<DamagedFile>),
    NoList,
}

/// Describes the list on the screen if the page cannot get a newer one.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct OldList {
    /// The server confirmed the list at this time.
    pub(crate) time: f64,
    /// The server could not read these files. Their records can be older than
    /// the list.
    pub(crate) damaged: Vec<DamagedFile>,
}

impl LayoutItems {
    /// Makes an empty list. The page downloads the real one when a person opens
    /// the Find page.
    pub fn new(download: Download, date_and_time: DateAndTime, times: RequestTimes) -> Self {
        Self {
            download,
            date_and_time,
            times,
            list: Signal::new(ItemSearch::new(Vec::new(), &[])),
            typed: Signal::new(String::new()),
            held: Signal::new(None),
            status: Signal::new(Status::Waiting),
        }
    }

    /// Returns true if there is a list to search.
    pub(crate) fn has_list(&self) -> bool {
        self.held.read().is_some()
    }

    /// Returns what a person needs to know. If the list is fine, there is
    /// nothing to know.
    pub(crate) fn notice(&self) -> Option<Notice> {
        let status = self.status.read().clone();

        // A list that is on the screen stays there.
        if let Some(held) = self.held.read().as_ref() {
            let old_list = || OldList {
                time: held.time,
                damaged: held.damaged.clone(),
            };
            return match status {
                Status::Newest if held.damaged.is_empty() => None,
                Status::Newest => Some(Notice::DamagedFiles(held.damaged.clone())),
                Status::DamagedFiles(files) => {
                    let mut old_list = old_list();
                    old_list.add_damaged_files(files);
                    Some(Notice::NoNewerList(old_list))
                }
                Status::Waiting => Some(Notice::GettingList),
                Status::NoAnswer => Some(Notice::NoConnection(old_list())),
                Status::StillReading | Status::NoFolder | Status::NoList => {
                    Some(Notice::NoNewerList(old_list()))
                }
            };
        }

        match status {
            Status::Newest => None,
            Status::Waiting | Status::StillReading => Some(Notice::GettingList),
            Status::NoFolder => Some(Notice::NoFolder),
            Status::DamagedFiles(files) => Some(Notice::DamagedFiles(files)),
            Status::NoList => Some(Notice::NoList),
            Status::NoAnswer => Some(Notice::CannotDownload),
        }
    }

    /// Forgets the result of the last request. The person then sees the message
    /// for a list that is on its way.
    pub(crate) fn start_over(mut self) {
        self.status.set(Status::Waiting);
    }

    pub(crate) async fn pause(self) {
        Delay::new(self.times.pause).await;
    }

    /// Gives the browser a moment to draw the list. Then gets the list ready
    /// for searches.
    pub(crate) async fn prepare_search(self) {
        Delay::new(DRAWING_TIME).await;
        self.list.peek().prepare();
    }

    /// Asks the server for the list once.
    pub(crate) async fn ask(mut self) {
        let result = within(self.times.longest_answer, self.read_answer()).await;
        self.status.set(result.unwrap_or_else(|problem| {
            warn(&problem);
            Status::NoAnswer
        }));
    }

    async fn read_answer(self) -> Result<Status> {
        let answer = (self.download)(ADDRESS).await?;

        match answer.status {
            OK => self.read_list(answer).await,
            STILL_READING => Ok(Status::StillReading),
            status => {
                let problem = anyhow!("the server answered with status {status}");
                Ok(bad_answer(&problem.into()))
            }
        }
    }

    async fn read_list(mut self, answer: Answer) -> Result<Status> {
        let held = self.held.peek().clone();
        let unchanged = held.filter(|held| held.etag.is_some() && held.etag == answer.etag);

        // With 18,000 items, this work and `prepare_search` stop the page for
        // seconds on a slow phone. If the page has the list, it does not read
        // it again.
        //
        // TODO: Split this work up, or move it off the browser's main thread.
        // While cars move, the page can stop again after every request.
        if let Some(held) = unchanged {
            let time = answer.time;
            self.held.set(Some(HeldList { time, ..held }));
            return Ok(Status::Newest);
        }

        let list: ItemList = match parse_list(&answer.text.await?) {
            Ok(list) => list,
            Err(problem) => return Ok(bad_answer(&problem.into())),
        };

        let Some(items) = list.items else {
            return Ok(reason_for_no_list(list.unreadable));
        };

        let type_names = type_names(&items)?;
        let list_to_search = ItemSearch::new(items, &[]).with_type_names(type_names);
        self.list.set(list_to_search);
        self.held.set(Some(HeldList {
            etag: answer.etag,
            time: answer.time,
            damaged: damaged_files(list.unreadable),
        }));
        Ok(Status::Newest)
    }
}

#[tracing::instrument(level = "trace", skip_all)]
fn parse_list(text: &str) -> serde_json::Result<ItemList> {
    serde_json::from_str(text)
}

// TODO: Show the cars and locomotives that could be read, even if one of the
// files is damaged. The server has to send them first.
fn reason_for_no_list(unreadable: Vec<UnreadablePart>) -> Status {
    if let [only] = unreadable.as_slice()
        && only.part == LayoutPart::Folder
    {
        return Status::NoFolder;
    }

    // The server can send a list without the DCC records, but not without the
    // other parts. Only these parts keep the list away.
    let missing = unreadable
        .into_iter()
        .filter(|part| part.part != LayoutPart::DccRecords && !part.has_older_copy);
    let (named, unnamed): (Vec<_>, Vec<_>) = missing.partition(|part| part.file.is_some());

    // A person who repairs only the named files would still get no list.
    if named.is_empty() || !unnamed.is_empty() {
        return Status::NoList;
    }

    Status::DamagedFiles(damaged_files(named))
}

impl OldList {
    // The server has no copy of these files, but the screen shows older records
    // from them.
    fn add_damaged_files(&mut self, files: Vec<DamagedFile>) {
        for file in files {
            if self.damaged.iter().any(|known| known.name == file.name) {
                continue;
            }

            self.damaged.push(DamagedFile {
                shows_older_records: true,
                ..file
            });
        }
    }
}

// If the server could not read a file twice in a row, it names the file.
fn damaged_files(unreadable: Vec<UnreadablePart>) -> Vec<DamagedFile> {
    let named = unreadable.into_iter().filter_map(|unreadable| {
        Some(DamagedFile {
            name: unreadable.file?,
            part: unreadable.part,
            shows_older_records: unreadable.has_older_copy,
        })
    });
    named.collect()
}

fn bad_answer(problem: &CapturedError) -> Status {
    warn(problem);
    Status::NoList
}
