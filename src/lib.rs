use seed::{prelude::*, *};
use whatlang::dev::{detect, raw_detect, Info, Lang, RawInfo, Script};

mod demo;
mod dial;
mod drum;
mod samples;
mod scores;
mod view;

use demo::Show;
use dial::Dial;
use drum::Drum;
use scores::Scores;

const DEMO_TICK_MS: u32 = 70;

// ------ ------
//     Init
// ------ ------

fn init(_: Url, orders: &mut impl Orders<Msg>) -> Model {
    let dial = Dial::new();
    let mut model = Model {
        drum: Drum::new(&dial),
        dial,
        demo: None,
        detection: Detection::new(String::new()),
        show_all_candidates: false,
        textarea: ElRef::default(),
    };

    if prefers_reduced_motion() {
        let text = samples::find(Lang::Epo).unwrap_or_default();
        model.set_text(text.to_string());
    } else {
        model.demo = Some(Demo {
            show: Show::gen_random(),
            _ticks: orders.stream_with_handle(streams::interval(DEMO_TICK_MS, || Msg::DemoTick)),
        });
    }
    model
}

fn prefers_reduced_motion() -> bool {
    window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .map_or(false, |query| query.matches())
}

// ------ ------
//     Model
// ------ ------

struct Model {
    /// For wide screens
    dial: Dial,
    /// For small screens
    drum: Drum,
    /// The text types itself until the visitor takes over.
    demo: Option<Demo>,
    detection: Detection,
    show_all_candidates: bool,
    textarea: ElRef<web_sys::HtmlTextAreaElement>,
}

impl Model {
    fn set_text(&mut self, text: String) {
        self.detection = Detection::new(text);
        self.drum.turn_to(self.detection.lang());
    }
}

struct Demo {
    show: Show,
    /// Dropping the handle stops the ticks.
    _ticks: StreamHandle,
}

struct Detection {
    text: String,
    info: Option<Info>,
    raw_info: RawInfo,
    scores: Scores,
}

impl Detection {
    fn new(text: String) -> Self {
        let raw_info = raw_detect(&text);
        Self {
            info: detect(&text),
            scores: Scores::new(&raw_info),
            raw_info,
            text,
        }
    }

    fn lang(&self) -> Option<Lang> {
        self.info.as_ref().map(Info::lang)
    }
}

// ------ ------
//    Update
// ------ ------

#[derive(Clone)]
enum Msg {
    DemoTick,
    TextFocused,
    TextChanged(String),
    Tune(Lang),
    ToggleAllCandidates,
}

fn update(msg: Msg, model: &mut Model, orders: &mut impl Orders<Msg>) {
    match msg {
        Msg::DemoTick => match model.demo.as_mut().and_then(|demo| demo.show.next()) {
            Some(text) => model.set_text(text),
            None => model.demo = None,
        },
        Msg::TextFocused => {
            // Select the demo text, so that typing or pasting replaces it.
            if model.demo.take().is_some() {
                let textarea = model.textarea.clone();
                orders.after_next_render(move |_| {
                    if let Some(textarea) = textarea.get() {
                        textarea.select();
                    }
                });
            }
        }
        Msg::TextChanged(text) => {
            model.demo = None;
            model.set_text(text);
        }
        Msg::Tune(lang) => {
            if let Some(text) = samples::find(lang) {
                model.demo = None;
                model.set_text(text.to_string());
            }
        }
        Msg::ToggleAllCandidates => model.show_all_candidates = !model.show_all_candidates,
    }
}

// ------ ------
//     Start
// ------ ------

// (This function is invoked by `init` function in `index.html`.)
#[wasm_bindgen(start)]
pub fn start() {
    fill_in_facts();

    // Mount the `app` to the element with the `id` "app".
    App::start("app", init, update, view::view);
}

/// Facts about whatlang in the static part of the page. They come from the library itself, so they
/// are always up to date.
fn fill_in_facts() {
    // `WHATLANG_VERSION` is set by `build.rs`.
    set_text("whatlang-version", env!("WHATLANG_VERSION"));
    set_text("lang-count", &Lang::all().len().to_string());
    set_text("script-count", &Script::all().len().to_string());
}

fn set_text(id: &str, text: &str) {
    if let Some(element) = document().get_element_by_id(id) {
        element.set_text_content(Some(text));
    }
}
