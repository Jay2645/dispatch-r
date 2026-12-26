//! Downloads the layout's cars and locomotives. If a person needs to know
//! something about the download, this module picks the message.

use std::pin::pin;
use std::time::Duration;

use dioxus::CapturedError;
use dioxus::core::anyhow;
use dioxus::prelude::*;
use dispatchrr_inventory::{ItemList, ItemSearch, LayoutPart, UnreadablePart};
use dispatchrr_web_shell::browser::{Answer, Download, warn};
use dispatchrr_web_shell::words::DateAndTime;
use futures_timer::Delay;
use futures_util::future::{Either, select};

use crate::type_text::type_names;

const ADDRESS: &str = "/api/v0/equipment/items";

// The browser needs a moment to draw a new list. If the page prepared the
// search at once, the person would see the list later.
const DRAWING_TIME: Duration = Duration::from_millis(100);

// These are HTTP statuses. The server sends 503 while it reads the layout for
// the first time.
const OK: u16 = 200;
const STILL_READING: u16 = 503;

/// Sets how often the page asks the server for the list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RequestTimes {
    /// The page waits this long before it asks the server again.
    pub pause: Duration,
    /// If an answer takes longer than this, it counts as no answer.
    pub longest_answer: Duration,
}

impl Default for RequestTimes {
    fn default() -> Self {
        Self {
            pause: Duration::from_secs(10),
            longest_answer: Duration::from_secs(30),
        }
    }
}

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

// Describes the list that the page holds.
#[derive(Debug, Clone)]
struct HeldList {
    etag: Option<String>,
    // The server confirmed the list at this time.
    time: f64,
}

// Holds the result of the last request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    // The page waits for the first answer since a person opened it.
    Waiting,
    // The server is still reading the layout for the first time.
    StillReading,
    // The page has the server's newest list.
    Newest,
    // The server has no list, because it cannot open the layout's folder.
    NoFolder,
    // The server has no list for another reason, or the page cannot use the
    // answer.
    NoList,
    NoAnswer,
}

/// The page shows one of these messages if there is a problem with the list or
/// if the list is on its way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Notice {
    GettingList,
    CannotDownload,
    /// The screen shows a list, but the server does not answer now. The number
    /// is the time of the list.
    NoConnection(f64),
    /// The screen shows a list, but the server answers without a list.
    NoNewerList(f64),
    NoFolder,
    NoList,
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
        let time = self.held.read().as_ref().map(|held| held.time);

        // A list that is on the screen stays there.
        match (*self.status.read(), time) {
            (Status::Newest, _) => None,
            (Status::Waiting, _) | (Status::StillReading, None) => Some(Notice::GettingList),
            (Status::NoAnswer, Some(time)) => Some(Notice::NoConnection(time)),
            (_, Some(time)) => Some(Notice::NoNewerList(time)),
            (Status::NoFolder, None) => Some(Notice::NoFolder),
            (Status::NoList, None) => Some(Notice::NoList),
            (Status::NoAnswer, None) => Some(Notice::CannotDownload),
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
        let answer = pin!(self.read_answer());
        let time_is_up = Delay::new(self.times.longest_answer);

        let result = match select(answer, time_is_up).await {
            Either::Left((result, _)) => result,
            Either::Right(_) => Err(anyhow!("the server took too long to answer").into()),
        };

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
        let unchanged = held.is_some_and(|held| held.etag.is_some() && held.etag == answer.etag);

        // With 18,000 items, this work and `prepare_search` stop the page for
        // seconds on a slow phone. If the page has the list, it does not read
        // it again.
        //
        // TODO: Split this work up, or move it off the browser's main thread.
        // While cars move, the page can stop again after every request.
        if !unchanged {
            let list: ItemList = match serde_json::from_str(&answer.text.await?) {
                Ok(list) => list,
                Err(problem) => return Ok(bad_answer(&problem.into())),
            };

            let Some(items) = list.items else {
                return Ok(reason_for_no_list(&list.unreadable));
            };

            let type_names = type_names(&items)?;
            let list = ItemSearch::new(items, &[]).with_type_names(type_names);
            self.list.set(list);
        }

        self.held.set(Some(HeldList {
            etag: answer.etag,
            time: answer.time,
        }));
        Ok(Status::Newest)
    }
}

fn reason_for_no_list(unreadable: &[UnreadablePart]) -> Status {
    if let [only] = unreadable
        && only.part == LayoutPart::Folder
    {
        return Status::NoFolder;
    }

    Status::NoList
}

fn bad_answer(problem: &CapturedError) -> Status {
    warn(problem);
    Status::NoList
}
