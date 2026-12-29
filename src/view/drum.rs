//! The dial of small screens, see `drum.rs`.

use super::receiver::view_native_name;
use crate::drum::Drum;
use crate::{Detection, Msg};
use seed::{prelude::*, *};
use whatlang::dev::Lang;

/// Height of a row in rem
const ROW_HEIGHT: f64 = 2.5;

pub fn view(drum: &Drum, detection: &Detection) -> Node<Msg> {
    div![
        C!["overflow-clip rounded-2xl bg-dial"],
        // It is a shortcut to the neighbors, screen readers and keyboards get the list below.
        div![
            C!["drum-window relative h-70 overflow-clip"],
            attrs! { At::AriaHidden => "true" },
            div![C![
                "absolute inset-x-0 top-1/2 h-0.5 -translate-y-1/2 bg-needle"
            ]],
            div![
                C!["absolute inset-x-0 top-1/2 transition-transform duration-500 ease-settle"],
                style! {
                    St::Transform => format!("translateY({}rem)", -(drum.position() + 0.5) * ROW_HEIGHT),
                },
                drum.rows()
                    .map(|(row, lang)| view_row(row, lang, drum.is_visible(row), detection)),
            ],
        ],
        view_list(detection),
    ]
}

fn view_row(row: i32, lang: Lang, is_visible: bool, detection: &Detection) -> Node<Msg> {
    let is_tuned = is_visible && detection.lang() == Some(lang);
    button![
        el_key(&row),
        C![
            "station absolute inset-x-0 flex h-10 cursor-pointer items-center pr-5 pl-8 text-left",
            if is_tuned { "is-tuned" } else { "" },
        ],
        style! {
            St::Top => unit!(f64::from(row) * ROW_HEIGHT, rem),
            "--score" => format!("{:.0}%", detection.scores.get(lang) * 100.0),
        },
        attrs! { At::Type => "button", At::TabIndex => -1 },
        ev(Ev::Click, move |_| Msg::Tune(lang)),
        span![C!["drum-scale absolute inset-y-0 left-0 w-3"]],
        span![C![
            "station-tick absolute top-1/2 left-0 h-0.5 w-5 -translate-y-1/2"
        ]],
        span![
            C!["station-name rounded-sm px-2 text-base leading-7 min-[23rem]:text-lg whitespace-nowrap"],
            view_native_name(lang)
        ],
        // The needle crosses the tuned row, and the English name is already next to the big one.
        IF!(!is_tuned && lang.name() != lang.eng_name() => span![
            C!["ml-auto pl-3 text-sm leading-5 whitespace-nowrap text-print-faint"],
            lang.eng_name()
        ]),
    ]
}

/// All languages in the native picker of the device. Scrolling the drum itself would get in the way of
/// scrolling the page.
fn view_list(detection: &Detection) -> Node<Msg> {
    let mut langs = Lang::all().to_vec();
    langs.sort_by_key(|lang| lang.eng_name());

    div![
        C!["relative flex h-12 items-center justify-between rounded-b-2xl border-t border-line px-5 text-sm text-ink -outline-offset-2 focus-within:outline-2 focus-within:outline-ink"],
        span![format!("All {} languages", langs.len())],
        svg![
            C!["size-4 fill-none stroke-soft"],
            attrs! {
                At::ViewBox => "0 0 24 24",
                At::StrokeWidth => "2",
                At::StrokeLinecap => "round",
                At::StrokeLineJoin => "round",
                At::AriaHidden => "true",
            },
            path![attrs! { At::D => "m7 15 5 5 5-5M7 9l5-5 5 5" }],
        ],
        select![
            C!["absolute inset-0 size-full cursor-pointer appearance-none text-base opacity-0"],
            attrs! {
                At::Value => detection.lang().map_or("", |lang| lang.code()),
                At::AriaLabel => "Load a sample text in a language",
            },
            input_ev(Ev::Change, |code| Lang::from_code(code).map(Msg::Tune)),
            option![attrs! { At::Value => "", At::Disabled => true, At::Hidden => true }],
            langs.into_iter().map(|lang| option![
                attrs! { At::Value => lang.code() },
                if lang.name() == lang.eng_name() {
                    lang.name().to_string()
                } else {
                    format!("{} – {}", lang.eng_name(), lang.name())
                }
            ]),
        ],
    ]
}
