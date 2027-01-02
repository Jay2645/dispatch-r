//! Checks what the Find page shows while it downloads the list, and when a
//! download fails. These tests run without a browser. A fake server in this
//! file answers the page.

use std::cell::RefCell;
use std::future::pending;
use std::time::Duration;

use dioxus::core::anyhow;
use dioxus::prelude::*;
use dispatchrr_core::TextFile;
use dispatchrr_equipment::{CommonType, InventoryItem};
use dispatchrr_inventory::{ItemList, LayoutPart, UnreadablePart};
use dispatchrr_inventory_screens::{FindPage, LayoutItems, TEXT_FILES};
use dispatchrr_web_shell::browser::{Answer, BrowserTask};
use dispatchrr_web_shell::requests::RequestTimes;
use dispatchrr_web_shell::words::Words;
use futures_timer::Delay;
use gibberish::untranslated_text;
use made_up_items::boxcar;
use screen::{FIND, LAST_BUTTON};

#[path = "../../dispatchrr-web-shell/tests/common/gibberish.rs"]
mod gibberish;
mod made_up_items;
mod screen;

const GETTING: &str = "<p>Getting your cars and locomotives…</p>";
const CANNOT_GET: &str = "<p>Can't get your list.</p>";
const CHECK: &str =
    "<p>Check that this device is online and that the computer running Dispatch-R is on.</p>";
const NO_FOLDER: &str =
    "<p>Can't open the layout's folder. Check that its drive or shared folder is connected.</p>";
const NO_CONNECTION: &str = "No connection.";
const NO_NEWER_LIST: &str = "Can't get a newer list. This list is from";
const TRY_AGAIN: &str = r#"data-control="try-again""#;
const SEARCH_BOX: &str = r#"id="find""#;
const HEADING: &str = r#"<h1 class="hidden-text" aria-busy=false>Find</h1>"#;

const NEVER: Duration = Duration::from_secs(3600);
const OFTEN: RequestTimes = RequestTimes {
    pause: Duration::from_millis(20),
    longest_answer: NEVER,
};
const ONCE: RequestTimes = RequestTimes {
    pause: NEVER,
    longest_answer: NEVER,
};

/// The fake server gives one of these answers to the next requests.
#[derive(Clone, Default)]
enum Reply {
    /// The request waits and gets no answer.
    #[default]
    Silence,
    /// The answer starts, but the rest of it never comes.
    Half,
    NoServer,
    Status(u16),
    File {
        etag: Option<&'static str>,
        json: String,
    },
}

#[derive(Default)]
struct Server {
    reply: Reply,
    time: f64,
    /// Counts the requests so far.
    requests: usize,
    /// Counts the requests that are under way now.
    running: usize,
    most_running: usize,
    /// Counts how many times the page read a whole file.
    files_read: usize,
}

thread_local! {
    static SERVER: RefCell<Server> = RefCell::default();
}

fn server<T>(use_server: impl FnOnce(&mut Server) -> T) -> T {
    SERVER.with_borrow_mut(use_server)
}

struct RunningRequest;

impl RunningRequest {
    fn start() -> Self {
        server(|server| {
            server.requests += 1;
            server.running += 1;
            server.most_running = server.most_running.max(server.running);
        });
        Self
    }
}

impl Drop for RunningRequest {
    fn drop(&mut self) {
        server(|server| server.running -= 1);
    }
}

fn fake_download(address: &'static str) -> BrowserTask<Result<Answer>> {
    Box::pin(async move {
        assert_eq!(address, "/api/v0/equipment/items");
        let running = RunningRequest::start();

        // An answer from a real server takes a moment.
        Delay::new(Duration::from_millis(5)).await;
        let (reply, time) = server(|server| (server.reply.clone(), server.time));
        let answer = |status, etag: Option<&str>, text| Answer {
            status,
            etag: etag.map(str::to_owned),
            time,
            text,
        };

        match reply {
            Reply::Silence => pending().await,
            Reply::Half => {
                let text = Box::pin(async move {
                    let _running = running;
                    pending().await
                });
                Ok(answer(200, None, text))
            }
            Reply::NoServer => Err(anyhow!("no server answers").into()),
            Reply::Status(status) => {
                // The status marks this answer as an error. The page must not
                // use the list in the answer.
                let list = r#"{"items": [], "unreadable": []}"#;
                let text = Box::pin(async { Ok(list.to_owned()) });
                Ok(answer(status, None, text))
            }
            Reply::File { etag, json } => {
                let text = Box::pin(async move {
                    let _running = running;
                    server(|server| server.files_read += 1);
                    Ok(json)
                });
                Ok(answer(200, etag, text))
            }
        }
    })
}

fn reply(reply: Reply) {
    server(|server| server.reply = reply);
}

fn reply_with_list(etag: Option<&'static str>, type_name: &str) {
    let mut car = boxcar();
    car.details.type_name = String::from(type_name);
    reply_with(etag, Some(vec![car]), Vec::new());
}

// If a file failed only once, the server does not name it.
fn unnamed(part: LayoutPart) -> UnreadablePart {
    UnreadablePart {
        part,
        file: None,
        has_older_copy: false,
    }
}

fn named(part: LayoutPart, file: &str) -> UnreadablePart {
    UnreadablePart {
        part,
        file: Some(file.to_owned()),
        has_older_copy: true,
    }
}

// The server never read this file.
fn missing(part: LayoutPart, file: &str) -> UnreadablePart {
    UnreadablePart {
        has_older_copy: false,
        ..named(part, file)
    }
}

fn reply_with_nothing(etag: Option<&'static str>, unreadable: Vec<UnreadablePart>) {
    reply_with(etag, None, unreadable);
}

fn reply_with(
    etag: Option<&'static str>,
    items: Option<Vec<InventoryItem>>,
    unreadable: Vec<UnreadablePart>,
) {
    let list = ItemList {
        items,
        unreadable,
        layout: None,
        next_code: None,
        places: vec![],
    };
    let json = serde_json::to_string(&list).unwrap_or_default();
    reply(Reply::File { etag, json });
}

#[component]
fn Page(files: Vec<TextFile>, times: RequestTimes) -> Element {
    let words = Words::new(&files, &[])?;
    use_context_provider(|| words);
    use_context_provider(|| {
        let date_and_time = |minute| {
            let date = "[Wednesday, November 25]".to_owned();
            Ok((date, format!("[8:{minute:02} PM]")))
        };
        LayoutItems::new(fake_download, date_and_time, times)
    });
    let is_open: Signal<bool> = use_context();

    rsx! {
        if is_open() {
            FindPage {}
        }
    }
}

// The page is open while the state is true.
type Screen = screen::Screen<bool>;

impl Screen {
    fn open(times: RequestTimes) -> Self {
        let files = [dispatchrr_equipment::TEXT_FILES, TEXT_FILES].concat();
        Self::open_in(files, times)
    }

    fn open_in(files: Vec<TextFile>, times: RequestTimes) -> Self {
        let props = PageProps { files, times };
        Self::draw(VirtualDom::new_with_props(Page, props), true)
    }

    async fn run_until_shown(&mut self, text: &str) {
        self.run_until(text, |screen| screen.html().contains(text))
            .await;
    }

    // Runs the page until it has started this many more requests.
    async fn run_until_requests(&mut self, count: usize) {
        let wanted = server(|server| server.requests) + count;
        self.run_until("requests", |_| server(|server| server.requests) >= wanted)
            .await;
    }

    async fn run_until_request_is_under_way(&mut self) {
        self.run_until("a request", |_| server(|server| server.running > 0))
            .await;
    }
}

fn notice(paragraphs: &str) -> String {
    format!(r#"<div role="status" class="notice" data-announce="">{paragraphs}</div>"#)
}

fn old_list(time: &str) -> String {
    let text = format!("<p>No connection. This list is from [Wednesday, November 25], {time}.</p>");
    notice(&text)
}

// A screen reader announces a change inside a box that is already there.
const NO_NOTICE: &str = r#"<div role="status" data-announce=""></div>"#;

#[tokio::test]
async fn a_message_shows_while_the_page_waits_for_the_first_list() {
    let mut screen = Screen::open(ONCE);
    screen.run_until_request_is_under_way().await;
    screen.assert_shows(
        &[&notice(GETTING), "aria-busy=true"],
        &[SEARCH_BOX, TRY_AGAIN],
    );

    reply(Reply::Status(503));
    let mut screen = Screen::open(OFTEN);
    screen.run_until_requests(3).await;
    screen.assert_shows(&[&notice(GETTING)], &[SEARCH_BOX, TRY_AGAIN]);

    reply_with_list(None, "Boxcar");
    screen.run_until_shown("Boxcar").await;
    screen.assert_shows(&[SEARCH_BOX, NO_NOTICE], &[GETTING, "aria-busy=true"]);
}

#[tokio::test]
async fn a_message_and_a_button_show_if_no_server_answers() {
    reply(Reply::NoServer);
    let mut screen = Screen::open(ONCE);
    screen.run_until_shown(CANNOT_GET).await;
    let message = notice(&[CANNOT_GET, CHECK].concat());
    screen.assert_shows(
        &[HEADING, &message, TRY_AGAIN, "Try again"],
        &[SEARCH_BOX, GETTING],
    );
}

// If the server answers, the connection works. The message must not send the
// person to check the connection.
#[tokio::test]
async fn a_short_message_shows_if_the_page_cannot_use_the_answer() {
    let not_a_list = Reply::File {
        etag: None,
        json: "<html></html>".to_owned(),
    };

    for bad_answer in [Reply::Status(404), Reply::Status(500), not_a_list] {
        reply(bad_answer.clone());
        let mut screen = Screen::open(OFTEN);
        screen.run_until_shown(CANNOT_GET).await;
        screen.assert_shows(&[&notice(CANNOT_GET)], &[SEARCH_BOX, TRY_AGAIN, CHECK]);

        reply_with_list(None, "Boxcar");
        screen.run_until_shown("Boxcar").await;
        reply(bad_answer);
        screen.run_until_shown(NO_NEWER_LIST).await;
        screen.assert_shows(&["Boxcar"], &[NO_CONNECTION]);
    }
}

#[tokio::test]
async fn an_old_list_stays_with_the_time_of_the_last_answer() {
    server(|server| server.time = 5.0);
    reply_with_list(Some("1"), "Boxcar");
    let mut screen = Screen::open(OFTEN);
    screen.run_until_shown("Boxcar").await;

    // The server sends the same list again at a later time.
    server(|server| server.time = 15.0);
    screen.run_until_requests(2).await;
    reply(Reply::NoServer);
    screen.run_until_shown(NO_CONNECTION).await;
    let message = old_list("[8:15 PM]");
    screen.assert_shows(&[&message, "Boxcar"], &[TRY_AGAIN, CANNOT_GET]);

    screen.type_in(FIND, "caboose");
    screen.run_until_shown("Nothing matches “caboose”.").await;

    reply_with_list(Some("1"), "Boxcar");
    screen
        .run_until("no message", |screen| screen.html().contains(NO_NOTICE))
        .await;
    screen.assert_shows(&[SEARCH_BOX], &[NO_CONNECTION]);
}

#[tokio::test]
async fn a_list_stays_while_a_new_server_reads_the_layout() {
    reply_with_list(Some("1"), "Boxcar");
    let mut screen = Screen::open(OFTEN);
    screen.run_until_shown("Boxcar").await;

    // If the layout is on a slow drive, the server can answer like this for a
    // long time.
    reply(Reply::Status(503));
    screen.run_until_shown(NO_NEWER_LIST).await;
    screen.assert_shows(&["Boxcar", SEARCH_BOX], &[GETTING]);
}

#[tokio::test]
async fn a_message_shows_if_the_server_cannot_open_the_folder() {
    reply_with_nothing(Some("1"), vec![unnamed(LayoutPart::Folder)]);
    let mut screen = Screen::open(OFTEN);
    screen.run_until_shown(NO_FOLDER).await;
    let shown = notice(NO_FOLDER);
    screen.assert_shows(&[&shown], &[SEARCH_BOX, TRY_AGAIN, CANNOT_GET]);

    reply(Reply::NoServer);
    screen.run_until_shown(CHECK).await;

    reply_with_nothing(Some("1"), vec![unnamed(LayoutPart::Folder)]);
    screen.run_until_shown(NO_FOLDER).await;

    reply_with_list(Some("2"), "Boxcar");
    screen.run_until_shown("Boxcar").await;
    screen.assert_shows(&[SEARCH_BOX, NO_NOTICE], &[NO_FOLDER]);
}

#[tokio::test]
async fn a_list_stays_if_a_new_server_has_no_list() {
    for unreadable in [unnamed(LayoutPart::Folder), unnamed(LayoutPart::Cars)] {
        reply_with_list(Some("1"), "Boxcar");
        let mut screen = Screen::open(OFTEN);
        screen.run_until_shown("Boxcar").await;
        let files_read = server(|server| server.files_read);

        reply_with_nothing(None, vec![unreadable]);
        screen.run_until_shown(NO_NEWER_LIST).await;
        screen.assert_shows(&["Boxcar", SEARCH_BOX], &[NO_FOLDER, CANNOT_GET]);
        assert!(server(|server| server.files_read) > files_read);

        // The page still has this list.
        reply_with_list(Some("1"), "Boxcar");
        screen.run_until_shown(NO_NOTICE).await;
        let files_read = server(|server| server.files_read);
        screen.run_until_requests(3).await;
        assert_eq!(server(|server| server.files_read), files_read);
    }
}

#[tokio::test]
async fn a_short_message_shows_if_the_server_has_no_list_for_another_reason() {
    for unreadable in [
        vec![unnamed(LayoutPart::Cars)],
        vec![unnamed(LayoutPart::Folder), unnamed(LayoutPart::Cars)],
        vec![
            unnamed(LayoutPart::Cars),
            named(LayoutPart::DccRecords, "decoders.txt"),
        ],
        Vec::new(),
    ] {
        reply_with_nothing(None, unreadable);
        let mut screen = Screen::open(ONCE);
        screen.run_until_shown(CANNOT_GET).await;
        screen.assert_shows(&[&notice(CANNOT_GET)], &[SEARCH_BOX, TRY_AGAIN, CHECK]);
    }
}

// Another program can take a moment to save a file. If the server could not
// read a file twice in a row, it names the file.
#[tokio::test]
async fn a_message_names_each_damaged_file_above_an_old_list() {
    let show = |etag, unreadable| reply_with(Some(etag), Some(vec![boxcar()]), unreadable);
    show("1", vec![unnamed(LayoutPart::Cars)]);
    let mut screen = Screen::open(OFTEN);
    screen.run_until_shown("Boxcar").await;
    screen.assert_shows(&[NO_NOTICE], &[]);

    show("2", vec![named(LayoutPart::Cars, "cars.txt")]);
    let cars = notice("<p>Can't read cars.txt. Your cars may be out of date.</p>");
    screen.run_until_shown(&cars).await;
    screen.assert_shows(&["Boxcar", SEARCH_BOX], &[TRY_AGAIN]);

    // The page gets the same list again. The message stays.
    screen.run_until_requests(3).await;
    screen.assert_shows(&[&cars], &[]);

    // The message about the file stays if the page cannot get a newer list.
    let cars = "</p><p>Can't read cars.txt. Your cars may be out of date.</p>";
    let problems = [
        (Reply::NoServer, NO_CONNECTION),
        (Reply::Status(500), NO_NEWER_LIST),
    ];

    for (problem, message) in problems {
        reply(problem);
        screen.run_until_shown(message).await;
        screen.assert_shows(&["Boxcar", cars], &[]);
    }

    let files = [
        (LayoutPart::Places, "places.txt"),
        (LayoutPart::Locomotives, "locomotives.txt"),
        (LayoutPart::DccRecords, "decoders.txt"),
    ];
    show("3", files.map(|(part, file)| named(part, file)).to_vec());
    let every_file = "<p>Can't read places.txt. Places may be out of date.</p>\
        <p>Can't read locomotives.txt. Your locomotives may be out of date.</p>\
        <p>Can't read decoders.txt. Your locomotives may be out of date.</p>";
    screen.run_until_shown(&notice(every_file)).await;

    // A new server has no list, because it cannot read the places and the cars.
    let files = [
        missing(LayoutPart::Places, "places.txt"),
        missing(LayoutPart::Cars, "cars.txt"),
    ];
    reply_with_nothing(None, files.to_vec());
    // The message then warns about the whole list. It names each file once.
    screen.run_until_shown(NO_NEWER_LIST).await;
    let all_files = format!("</p>{every_file}<p>Can't read cars.txt. Your cars may");
    screen.assert_shows(&["Boxcar", SEARCH_BOX, &all_files], &[]);

    reply_with_list(Some("4"), "Boxcar");
    screen.run_until_shown(NO_NOTICE).await;
}

#[tokio::test]
async fn a_message_names_each_damaged_file_in_place_of_a_list() {
    let files = [
        (LayoutPart::Places, "places.txt"),
        (LayoutPart::Cars, "cars.txt"),
        (LayoutPart::Locomotives, "locomotives.txt"),
    ];
    let unreadable = files.map(|(part, file)| missing(part, file)).to_vec();
    reply_with_nothing(Some("1"), unreadable);
    let mut screen = Screen::open(OFTEN);
    let every_file = "<p>Can't read places.txt.</p>\
        <p>Can't read cars.txt.</p>\
        <p>Can't read locomotives.txt.</p>";
    screen.run_until_shown(&notice(every_file)).await;
    screen.assert_shows(&[HEADING], &[SEARCH_BOX, TRY_AGAIN, CANNOT_GET]);

    // The server has older cars, and it can send a list without DCC records.
    // Only the file with the places keeps the list away.
    let old_cars = named(LayoutPart::Cars, "cars.txt");
    let places = missing(LayoutPart::Places, "places.txt");
    let no_dcc = unnamed(LayoutPart::DccRecords);
    reply_with_nothing(Some("2"), vec![places, old_cars, no_dcc]);
    let only_places = "<p>Can't read places.txt.</p>";
    screen.run_until_shown(&notice(only_places)).await;

    // The server has no name for the second problem.
    let places = missing(LayoutPart::Places, "places.txt");
    reply_with_nothing(Some("3"), vec![places, unnamed(LayoutPart::Cars)]);
    screen.run_until_shown(&notice(CANNOT_GET)).await;
    reply_with_nothing(Some("4"), vec![missing(LayoutPart::Cars, "cars.txt")]);
    screen.run_until_shown("cars.txt").await;

    // The page cannot use this answer. The old message about files goes away.
    reply(Reply::Status(500));
    screen.run_until_shown(&notice(CANNOT_GET)).await;

    reply_with_list(Some("5"), "Boxcar");
    screen.run_until_shown("Boxcar").await;
    screen.assert_shows(&[NO_NOTICE], &["cars.txt"]);
}

// The server can send a list without the DCC records. The locomotives that have
// only a DCC record are then missing.
#[tokio::test]
async fn a_message_above_the_list_names_a_file_with_missing_records() {
    let decoders = missing(LayoutPart::DccRecords, "decoders.txt");
    reply_with(Some("1"), Some(vec![boxcar()]), vec![decoders]);
    let mut screen = Screen::open(OFTEN);
    let message = notice("<p>Can't read decoders.txt.</p>");
    screen.run_until_shown(&message).await;
    screen.assert_shows(&["Boxcar", SEARCH_BOX], &["out of date"]);
}

// The page stands still for a second when it reads a long list.
#[tokio::test]
async fn the_page_reads_a_list_only_if_the_list_changed() {
    let files_read = || server(|server| server.files_read);
    reply_with_list(Some("1"), "Boxcar");
    let mut screen = Screen::open(OFTEN);
    screen.run_until_requests(4).await;
    assert_eq!(files_read(), 1);

    reply_with_list(Some("2"), "Caboose");
    screen.run_until_requests(4).await;
    assert_eq!(files_read(), 2);

    // Newer cars wait for the next search.
    screen.assert_shows(&["Boxcar"], &["Caboose"]);
    screen.type_in(FIND, "caboose");
    screen.run_until_shown("Caboose").await;

    // This answer has no `ETag`. If an answer has no `ETag`, the page reads the
    // list again.
    reply_with_list(None, "Caboose");
    screen.run_until_requests(4).await;
    assert!(files_read() > 3, "{}", files_read());
}

#[tokio::test]
async fn the_try_again_button_asks_at_once() {
    reply(Reply::NoServer);
    let mut screen = Screen::open(ONCE);
    screen.run_until_shown(TRY_AGAIN).await;

    reply_with_list(None, "Boxcar");
    screen.click(LAST_BUTTON);
    screen.run_until_shown(&notice(GETTING)).await;
    screen.assert_shows(&[], &[TRY_AGAIN]);
    screen.run_until_shown("Boxcar").await;
}

#[tokio::test]
async fn the_try_again_button_stops_a_request_that_gets_no_answer() {
    reply(Reply::NoServer);
    let mut screen = Screen::open(OFTEN);
    screen.run_until_shown(TRY_AGAIN).await;
    reply(Reply::Silence);
    screen.run_until_requests(1).await;

    // The old request gets no answer. A new request gets one.
    screen.run_for(Duration::from_millis(50)).await;
    reply_with_list(None, "Boxcar");
    screen.click(LAST_BUTTON);
    screen.run_until_shown("Boxcar").await;
    assert_eq!(server(|server| server.most_running), 1);
}

#[tokio::test]
async fn an_answer_that_takes_too_long_is_no_answer() {
    let impatient = RequestTimes {
        longest_answer: Duration::from_millis(50),
        ..ONCE
    };

    for slow in [Reply::Silence, Reply::Half] {
        reply(slow);
        let mut screen = Screen::open(impatient);
        screen.assert_shows(&[GETTING], &[]);
        screen.run_until_shown(CHECK).await;
        assert_eq!(server(|server| server.running), 0);
    }
}

#[tokio::test]
async fn the_page_waits_before_it_asks_again() {
    reply_with_list(Some("1"), "Boxcar");
    let mut screen = Screen::open(ONCE);
    screen.run_until_shown("Boxcar").await;

    screen.run_for(Duration::from_millis(500)).await;

    assert_eq!(server(|server| server.requests), 1);
}

#[test]
fn the_page_asks_every_ten_seconds_and_waits_for_thirty() {
    let times = RequestTimes::default();
    assert_eq!(times.pause, Duration::from_secs(10));
    assert_eq!(times.longest_answer, Duration::from_secs(30));
}

#[tokio::test]
async fn the_list_and_the_search_are_still_there_when_a_person_comes_back() {
    reply_with_list(Some("1"), "Boxcar");
    let mut screen = Screen::open(ONCE);
    screen.run_until_shown("Boxcar").await;
    screen.type_in(FIND, "caboose");
    screen.set_state(false);
    screen.assert_shows(&[], &[SEARCH_BOX]);

    reply(Reply::Silence);
    screen.set_state(true);
    screen.run_until_request_is_under_way().await;
    screen.assert_shows(
        &[
            r#"value="caboose""#,
            "Nothing matches “caboose”.",
            &notice(GETTING),
        ],
        &[],
    );

    // The person sees a newer list without a new search.
    screen.set_state(false);
    reply_with_list(Some("2"), "Caboose");
    screen.set_state(true);
    screen.run_until_shown("<table").await;
    screen.assert_shows(&[r#"value="caboose""#, NO_NOTICE], &[]);
}

#[tokio::test]
async fn an_old_list_says_so_if_no_server_answers_a_person_who_comes_back() {
    server(|server| server.time = 15.0);
    reply_with_list(Some("1"), "Boxcar");
    let mut screen = Screen::open(ONCE);
    screen.run_until_shown("Boxcar").await;
    screen.set_state(false);

    reply(Reply::NoServer);
    screen.set_state(true);
    screen.run_until_shown(&old_list("[8:15 PM]")).await;
    screen.assert_shows(&["Boxcar"], &[TRY_AGAIN]);
}

// The message above the rows appears and goes away, so the rows move anyway.
#[tokio::test]
async fn the_rows_are_from_the_list_that_the_message_names() {
    reply_with_list(Some("1"), "Boxcar");
    let mut screen = Screen::open(OFTEN);
    screen.run_until_shown("Boxcar").await;
    reply_with_list(Some("2"), "Caboose");
    screen.run_until_requests(3).await;
    screen.assert_shows(&["Boxcar"], &["Caboose"]);

    reply(Reply::NoServer);
    screen.run_until_shown(NO_CONNECTION).await;
    screen.assert_shows(&["Caboose"], &["Boxcar"]);

    reply_with_list(Some("3"), "Hopper");
    screen.run_until_shown(NO_NOTICE).await;
    screen.assert_shows(&["Hopper"], &["Caboose"]);
}

// One message can take the place of another. The person then sees the rows of
// the newest list, as they do when a message appears.
#[tokio::test]
async fn the_rows_are_from_the_newest_list_when_the_message_changes() {
    let show = |etag, type_name: &str| {
        let mut car = boxcar();
        car.details.type_name = String::from(type_name);
        let damaged = named(LayoutPart::DccRecords, "decoders.txt");
        reply_with(Some(etag), Some(vec![car]), vec![damaged]);
    };
    reply_with_list(Some("1"), "Boxcar");
    let mut screen = Screen::open(OFTEN);
    screen.run_until_shown("Boxcar").await;

    // The person leaves the page and comes back.
    screen.set_state(false);
    show("2", "Caboose");
    screen.set_state(true);
    screen.assert_shows(&["Boxcar"], &["Caboose"]);
    screen.run_until_shown("decoders.txt").await;
    screen.assert_shows(&["Caboose"], &["Boxcar"]);

    reply(Reply::NoServer);
    screen.run_until_shown(NO_CONNECTION).await;
    show("3", "Hopper");
    screen.run_until_shown("Hopper").await;
    screen.assert_shows(&["decoders.txt"], &["Caboose", NO_CONNECTION]);

    // The message stays the same, so the rows do not move.
    show("4", "Gondola");
    screen.run_until_requests(3).await;
    screen.assert_shows(&["Hopper"], &["Gondola"]);

    reply(Reply::NoServer);
    screen.run_until_shown(NO_CONNECTION).await;
    screen.assert_shows(&["Gondola"], &["Hopper"]);
}

#[tokio::test]
async fn two_requests_never_run_at_the_same_time() {
    let mut screen = Screen::open(OFTEN);
    screen.run_until_request_is_under_way().await;

    // The first request is still under way.
    screen.set_state(false);
    screen.set_state(true);
    screen.run_until_request_is_under_way().await;
    assert_eq!(server(|server| server.requests), 2);
    assert_eq!(server(|server| server.most_running), 1);
}

fn above_the_search_box(screen: &Screen) -> String {
    let page = screen.html();
    assert!(page.contains(SEARCH_BOX), "{page}");
    page.split(SEARCH_BOX).take(1).collect()
}

#[tokio::test]
async fn a_search_finds_a_car_by_the_readable_name_of_its_type() {
    let mut hopper = boxcar();
    hopper.details.type_name = String::from("HopCoal");
    hopper.details.common_type = Some(CommonType::CoalHopper);
    let mut caboose = boxcar();
    caboose.details.type_name = String::from("Caboose");
    reply_with(None, Some(vec![hopper, caboose]), Vec::new());
    let mut screen = Screen::open(ONCE);
    screen.run_until_shown("Coal Hopper").await;

    screen.type_in(FIND, "coal hopper");
    let found_one = |screen: &Screen| !screen.html().contains("Caboose");
    screen.run_until("the search", found_one).await;
    screen.assert_shows(&["Coal Hopper"], &["HopCoal"]);
}

#[tokio::test]
async fn every_message_comes_from_a_text_file() {
    let klingon = vec![TextFile {
        language: "tlh",
        ..TEXT_FILES[1]
    }];
    let folder = vec![unnamed(LayoutPart::Folder)];
    server(|server| server.time = 15.0);
    let mut screen = Screen::open_in(klingon.clone(), OFTEN);
    let assert_translated = |screen: &Screen| {
        assert_eq!(untranslated_text(&screen.html()), [""; 0]);
    };
    screen.run_until_request_is_under_way().await;
    assert_translated(&screen);

    for (reply_now, paragraphs) in [(Reply::NoServer, 2), (Reply::Status(503), 1)] {
        reply(reply_now);
        let mut screen = Screen::open_in(klingon.clone(), OFTEN);
        let count = |screen: &Screen| screen.html().matches("<p>").count();
        screen
            .run_until("paragraphs", |screen| count(screen) == paragraphs)
            .await;
        assert_translated(&screen);

        let earlier_message = screen.html();
        reply_with_nothing(None, folder.clone());
        screen
            .run_until("the folder", |screen| screen.html() != earlier_message)
            .await;
        assert_translated(&screen);
    }

    let files = [
        LayoutPart::Places,
        LayoutPart::Cars,
        LayoutPart::Locomotives,
    ];
    let damaged = files.map(|part| missing(part, "[file]")).to_vec();
    reply_with_nothing(None, damaged);
    let mut screen = Screen::open_in(klingon.clone(), OFTEN);
    screen.run_until_shown("[file]").await;
    assert_translated(&screen);

    let mut car = boxcar();
    "[Boxcar]".clone_into(&mut car.details.type_name);
    let damaged = files.map(|part| named(part, "[file]")).to_vec();
    reply_with(None, Some(vec![car]), damaged);
    screen.run_until_shown(SEARCH_BOX).await;
    let message = above_the_search_box(&screen);
    assert!(message.contains("[file]"), "{message}");
    assert_eq!(untranslated_text(&message), [""; 0]);

    reply_with_list(None, "[Boxcar]");
    let mut screen = Screen::open_in(klingon.clone(), OFTEN);
    screen.run_until_shown("[Boxcar]").await;
    reply(Reply::NoServer);
    screen.run_until_shown("[8:15 PM]").await;
    let no_connection = above_the_search_box(&screen);
    assert_eq!(untranslated_text(&no_connection), [""; 0]);

    reply(Reply::Status(500));
    screen
        .run_until("another message", |screen| {
            above_the_search_box(screen) != no_connection
        })
        .await;
    assert_eq!(untranslated_text(&above_the_search_box(&screen)), [""; 0]);
}
