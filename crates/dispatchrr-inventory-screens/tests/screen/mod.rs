//! Runs a screen without a browser. A test can press the screen's buttons, type
//! into its search box, and read its HTML.

use std::any::Any;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use dioxus::core::{AttributeValue, ElementId, Mutation, ScopeId};
use dioxus::prelude::*;
use dioxus_html::{
    PlatformEventData, SerializedFormData, SerializedHtmlEventConverter, SerializedMouseData,
    set_event_converter,
};
use futures_timer::Delay;

pub const FIND: &str = "find";
const FORM: &str = "form";
pub const STILL_TO_LABEL: &str = "still-to-label";

/// Names the button that the page drew last. If the name of a button never
/// changes, the name is not in the list of changes to the page.
pub const LAST_BUTTON: &str = "last-button";
pub const CANCEL: &str = "cancel";

// If the screen is broken, many tests wait this long. The check `mutants-diff`
// breaks the code on purpose, and it stops the tests after about 30 seconds.
const LONGEST_WAIT: Duration = Duration::from_secs(3);

pub struct Screen<T: 'static> {
    page: VirtualDom,
    state: Signal<T>,
    // Maps the name of each control to its number.
    controls: HashMap<String, ElementId>,
    /// `run_until` fails after this long. A test that waits for a real server
    /// can make it longer.
    pub longest_wait: Duration,
}

impl<T> Screen<T> {
    /// Draws the page. The page gets `state` as a signal in a
    /// [Dioxus](https://dioxuslabs.com/) context.
    pub fn draw(page: VirtualDom, state: T) -> Self {
        set_event_converter(Box::new(SerializedHtmlEventConverter));
        let state = page.in_scope(ScopeId::ROOT, || Signal::new(state));
        let mut page = page.with_root_context(state);
        let changes = page.rebuild_to_vec().edits;
        let mut screen = Self {
            page,
            state,
            controls: HashMap::new(),
            longest_wait: LONGEST_WAIT,
        };
        screen.remember_controls(changes);
        screen.render();
        screen
    }

    // Dioxus gives each control a number when it draws the control. The numbers
    // are only in the list of changes to the page.
    fn remember_controls(&mut self, changes: Vec<Mutation>) {
        for change in changes {
            let (name, value, id) = match change {
                Mutation::SetAttribute {
                    name, value, id, ..
                } => (name, value, id),
                Mutation::NewEventListener { name, id } if name == "click" => {
                    self.controls.insert(LAST_BUTTON.to_owned(), id);
                    self.remember_cancel(id);
                    continue;
                }
                Mutation::NewEventListener { name, id } if name == "submit" => {
                    self.controls.insert(FORM.to_owned(), id);
                    continue;
                }
                _ => continue,
            };

            let control = match (name, value) {
                ("placeholder", _) => FIND.to_owned(),
                ("aria-pressed", _) => STILL_TO_LABEL.to_owned(),
                ("data-control", AttributeValue::Text(control)) => control,
                _ => continue,
            };

            self.controls.insert(control, id);
        }
    }

    // Cancel is the first button of a form that listens for clicks.
    fn remember_cancel(&mut self, button: ElementId) {
        if self.controls.contains_key(FORM) {
            self.controls.entry(CANCEL.to_owned()).or_insert(button);
        }
    }

    fn render(&mut self) {
        let changes = self.page.render_immediate_to_vec().edits;
        self.remember_controls(changes);
    }

    pub fn set_state(&mut self, new_state: T) {
        let mut state = self.state;
        self.page.in_runtime(|| state.set(new_state));
        self.render();
    }

    pub fn html(&self) -> String {
        // Fluent puts the first two marks around a value. People cannot see
        // them.
        dioxus_ssr::render(&self.page)
            .replace(['\u{2068}', '\u{2069}'], "")
            .replace("&#39;", "'")
    }

    pub fn send(&mut self, control: &str, event: &str, data: PlatformEventData) {
        let id = self.controls.get(control).copied();
        assert!(id.is_some(), "the page never had the control {control}");
        let data: Rc<dyn Any> = Rc::new(data);
        let event_data = Event::new(data, true);
        self.page
            .runtime()
            .handle_event(event, event_data, id.unwrap_or_default());
        self.render();
    }

    pub fn click(&mut self, button: &str) {
        let data = PlatformEventData::new(Box::new(SerializedMouseData::default()));
        self.send(button, "click", data);
    }

    /// Replaces the text in a field.
    pub fn type_in(&mut self, field: &str, text: &str) {
        self.send(field, "input", form_data(text));
    }

    /// Lets the screen run for this long.
    pub async fn run_for(&mut self, time: Duration) {
        let mut end = Delay::new(time);

        loop {
            tokio::select! {
                // On a busy computer, the screen's timer and the test's timer
                // can finish at the same moment. If they do, the `biased` line
                // lets the screen run before the test.
                biased;
                () = self.page.wait_for_work() => self.render(),
                () = &mut end => return,
            }
        }
    }

    /// Runs the screen until `is_done` returns true. If that takes too long,
    /// the test fails.
    pub async fn run_until(&mut self, wanted: &str, is_done: impl Fn(&Self) -> bool) {
        let start = Instant::now();

        while !is_done(self) {
            assert!(
                start.elapsed() < self.longest_wait,
                "waited for {wanted}: {}",
                self.html()
            );
            self.run_for(Duration::from_millis(5)).await;
        }
    }

    #[track_caller]
    pub fn assert_shows(&self, wanted: &[&str], unwanted: &[&str]) {
        let page = self.html();

        for text in wanted {
            assert!(page.contains(text), "{text} is missing: {page}");
        }

        for text in unwanted {
            assert!(!page.contains(text), "{text} is on the page: {page}");
        }
    }
}

/// Makes the data for an event in a form. `text` is the new text of a field.
pub fn form_data(text: &str) -> PlatformEventData {
    let data = SerializedFormData::new(text.to_owned(), Vec::new());
    PlatformEventData::new(Box::new(data))
}
