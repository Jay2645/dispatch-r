//! Checks the line about failed backups. These tests run without a browser. A
//! fake server in this file answers the page.

mod common;
#[path = "../../dispatchrr-inventory-screens/tests/screen/mod.rs"]
mod screen;

use std::cell::RefCell;
use std::time::Duration;

use dioxus::core::anyhow;
use dioxus::prelude::*;
use dispatchrr_core::backup::{BackupFailure, BackupProblem, BackupState};
use dispatchrr_web_shell::Home;
use dispatchrr_web_shell::backup_message::Backups;
use dispatchrr_web_shell::browser::{Answer, BrowserTask};
use dispatchrr_web_shell::frame::{Job, JobGroup, show_frame};
use dispatchrr_web_shell::requests::RequestTimes;
use dispatchrr_web_shell::views::View;
use dispatchrr_web_shell::words::{TEXT_FILES, Words};

use common::use_settings;

const TIMES: RequestTimes = RequestTimes {
    pause: Duration::from_millis(10),
    longest_answer: Duration::from_millis(500),
};
const SEVERAL_ANSWERS: Duration = Duration::from_millis(60);

const LINE: &str = r#"class="backup-line""#;

#[derive(Default)]
struct Server {
    // If this is `None`, the page gets no answer.
    state: Option<BackupState>,
    answers_only_once: bool,
}

thread_local! {
    static SERVER: RefCell<Server> = RefCell::default();
}

fn fake_download(address: &'static str) -> BrowserTask<Result<Answer>> {
    Box::pin(async move {
        assert_eq!(address, "/api/v0/layout/backup");
        let state = SERVER.with_borrow_mut(|server| {
            if server.answers_only_once {
                server.state.take()
            } else {
                server.state.clone()
            }
        });
        let state = state.ok_or_else(|| anyhow!("no server answers"))?;
        let text = serde_json::to_string(&state)?;

        Ok(Answer {
            status: 200,
            etag: None,
            time: 0.0,
            text: Box::pin(async { Ok(text) }),
        })
    })
}

fn failure(reason: BackupProblem, failed_tries: u32) -> BackupFailure {
    BackupFailure {
        reason,
        failed_tries,
        last_backup: Some(15),
    }
}

fn server_has(failure: Option<BackupFailure>) {
    SERVER.with_borrow_mut(|server| {
        server.state = Some(BackupState {
            was_tried: true,
            failure,
        });
        server.answers_only_once = false;
    });
}

// The next answer makes the page remove the text for screen readers. On a busy
// computer, that answer can arrive before the test reads the text. If the
// server answers only once, the text stays.
fn server_answers_once(failure: Option<BackupFailure>) {
    server_has(failure);
    SERVER.with_borrow_mut(|server| server.answers_only_once = true);
}

fn server_fails(reason: BackupProblem, failed_tries: u32) {
    server_has(Some(failure(reason, failed_tries)));
}

#[component]
fn Page(has_wide_bar: bool) -> Element {
    let words = Words::new(TEXT_FILES, &[])?;
    use_context_provider(|| words);
    use_context_provider(|| {
        let time_or_day = |minute| Ok(format!("[8:{minute:02} PM]"));
        Backups::new(fake_download, time_or_day, TIMES)
    });
    let backups: Backups = use_context();
    use_hook(|| backups.set_has_wide_bar(has_wide_bar));
    let fragment: Signal<&str> = use_context();
    show_frame(Home, &[SHOP], fragment(), use_settings())
}

const SHOP: Job = Job {
    view: View {
        name: "shop",
        draw: SearchView,
    },
    group: JobGroup::BehindTheScenes,
    is_common: false,
    label: || Ok("Shop".to_owned()),
    short_label: || Ok("Shop".to_owned()),
    summary: || Ok("Do a job".to_owned()),
    icon: "M3 17h18",
};

#[component]
fn SearchView() -> Element {
    let mut typed = use_signal(String::new);

    rsx! {
        h1 { "Shop" }
        input {
            placeholder: String::from("Find"),
            value: typed(),
            oninput: move |event| typed.set(event.value()),
        }
    }
}

// The state is the end of the web address, such as `#home`.
type Screen = screen::Screen<&'static str>;

fn open_page() -> Screen {
    open_page_with(false)
}

fn open_page_with(has_wide_bar: bool) -> Screen {
    let page = VirtualDom::new_with_props(Page, PageProps { has_wide_bar });
    Screen::draw(page, "#home")
}

impl Screen {
    async fn run_until_shown(&mut self, text: &str) {
        self.run_until(text, |screen| screen.html().contains(text))
            .await;
    }

    async fn run_until_heard(&mut self, text: &str) {
        self.run_until_shown(&heard(text)).await;
    }
}

// A screen reader announces the text in this paragraph when it changes.
fn heard(text: &str) -> String {
    format!(r#"<p role="status" class="hidden-text" data-announce="">{text}</p>"#)
}

#[tokio::test]
async fn the_line_shows_after_the_second_failed_try_and_goes_away_after_a_backup() {
    server_fails(BackupProblem::FolderNotFound, 1);
    let mut page = open_page();
    page.run_for(SEVERAL_ANSWERS).await;
    page.assert_shows(&[&heard("")], &[LINE]);

    let second_failure = failure(BackupProblem::FolderNotFound, 2);
    server_answers_once(Some(second_failure.clone()));
    page.run_until_heard("No backup since [8:15 PM]").await;
    page.assert_shows(&[LINE], &[]);
    server_has(Some(second_failure));
    page.run_until_heard("").await;
    page.assert_shows(&[LINE], &[]);

    server_answers_once(None);
    page.run_until_heard("Every change has a backup.").await;
    page.assert_shows(&[], &[LINE]);
    server_has(None);
    page.run_until_heard("").await;
}

#[tokio::test]
async fn the_line_is_in_a_wide_top_bar_or_below_a_narrow_one() {
    server_fails(BackupProblem::Other, 2);

    for has_wide_bar in [true, false] {
        let mut page = open_page_with(has_wide_bar);
        page.run_until_shown(LINE).await;
        let html = page.html();
        assert_eq!(html.matches(LINE).count(), 1, "{html}");

        let is_before_settings = html.find(LINE) < html.find("your-settings");
        assert_eq!(is_before_settings, has_wide_bar, "{html}");
    }
}

// If the server starts again, it first has no news about the backups. It then
// counts the failed tries from the start. The layout's folder still has old
// data then. The line has to stay.
#[tokio::test]
async fn the_line_stays_if_the_server_starts_again() {
    server_fails(BackupProblem::FolderDiskFull, 5);
    let mut page = open_page();
    page.run_until_shown(LINE).await;

    SERVER.with_borrow_mut(|server| server.state = Some(BackupState::default()));
    page.run_for(SEVERAL_ANSWERS).await;
    page.assert_shows(&[LINE, &heard("")], &[]);

    server_fails(BackupProblem::FolderDiskFull, 1);
    page.run_for(SEVERAL_ANSWERS).await;
    page.assert_shows(&[LINE, &heard("")], &[]);
}

// The check of the page in ci.yml uses the same file.
#[tokio::test]
async fn the_made_up_report_shows_the_line() -> Result<()> {
    let report = include_str!("../../dispatchrr-core/tests/made-up-backup-state.json");
    let state = serde_json::from_str(report)?;
    SERVER.with_borrow_mut(|server| server.state = Some(state));
    open_page().run_until_shown(LINE).await;
    Ok(())
}

#[tokio::test]
async fn the_line_stays_while_no_server_answers() {
    server_fails(BackupProblem::FolderDiskFull, 2);
    let mut page = open_page();
    page.run_until_shown(LINE).await;
    SERVER.with_borrow_mut(|server| server.state = None);
    page.run_for(SEVERAL_ANSWERS).await;
    page.assert_shows(&[LINE], &[]);
}

#[tokio::test]
async fn an_open_panel_stays_open_when_the_line_comes() {
    server_has(None);
    let mut page = open_page();
    page.click("your-settings");
    page.assert_shows(&["settings-panel"], &[]);

    server_fails(BackupProblem::FolderDiskFull, 2);
    page.run_until_shown(LINE).await;
    page.assert_shows(&["settings-panel"], &[]);
}

#[tokio::test]
async fn a_person_can_keep_typing_while_the_line_comes_and_goes() {
    server_has(None);
    let mut page = open_page();
    page.set_state("#shop");
    page.type_in(screen::FIND, "Santa Fe");
    let text = r#"value="Santa Fe""#;

    server_fails(BackupProblem::FolderDiskFull, 2);
    page.run_until_shown(LINE).await;
    page.assert_shows(&[text], &[]);

    server_has(None);
    page.run_until("no line", |page| !page.html().contains(LINE))
        .await;
    page.assert_shows(&[text], &[]);
}

#[tokio::test]
async fn a_layout_without_any_backup_shows_no_time() {
    server_answers_once(Some(BackupFailure {
        last_backup: None,
        ..failure(BackupProblem::Other, 2)
    }));
    let mut page = open_page();
    page.run_until_heard("No backup yet").await;
    page.assert_shows(&[LINE], &["since"]);
}
