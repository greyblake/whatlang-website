//! A world band receiver: the text goes in, and the needle tunes to the detected language.

use super::drum;
use crate::dial::{Band, Dial, Station};
use crate::{Detection, Model, Msg};
use seed::{prelude::*, *};
use whatlang::dev::{Info, Lang};

/// Confidence above which whatlang calls a detection reliable.
const RELIABLE_PERCENT: u32 = 90;

pub fn view(model: &Model) -> Node<Msg> {
    let detection = &model.detection;
    div![
        C!["grid gap-2 rounded-3xl bg-panel p-2 shadow-chassis sm:grid-cols-2 lg:grid-cols-12"],
        div![
            C!["rounded-2xl bg-well focus-within:outline-2 focus-within:outline-ink sm:col-span-2 lg:col-span-12 xl:col-span-7"],
            view_textarea(model),
        ],
        div![
            C!["flex min-w-0 flex-col justify-between gap-6 rounded-2xl p-5 lg:col-span-7 lg:p-6 xl:col-span-5 xl:h-56"],
            div![
                div![C!["flex h-14 items-center lg:h-20"], view_native_name_big(detection)],
                div![C!["mt-3"], view_caption(detection)],
            ],
            view_confidence(detection.info.as_ref()),
        ],
        div![
            C!["min-w-0 lg:col-span-5 xl:hidden"],
            drum::view(&model.drum, detection)
        ],
        div![
            C!["hidden xl:col-span-12 xl:block"],
            view_dial(&model.dial, detection)
        ],
    ]
}

fn view_textarea(model: &Model) -> Node<Msg> {
    textarea![
        el_ref(&model.textarea),
        C!["block w-full resize-none outline-none placeholder:text-faint h-52 bg-transparent p-5 text-lg leading-relaxed text-ink sm:h-44 lg:p-6 lg:text-xl lg:leading-relaxed xl:h-56"],
        attrs! {
            At::Value => model.detection.text,
            At::Placeholder => "Type or paste text in any language",
            At::SpellCheck => "false",
            At::Custom("dir".into()) => "auto",
            At::AriaLabel => "Text to detect the language of",
        },
        ev(Ev::Focus, |_| Msg::TextFocused),
        input_ev(Ev::Input, Msg::TextChanged),
    ]
}

/// The detected language, big.
fn view_native_name_big(detection: &Detection) -> Node<Msg> {
    match detection.lang() {
        Some(lang) => {
            let size = match lang.name().chars().count() {
                0..=9 => "text-5xl lg:text-7xl",
                10..=12 => "text-4xl min-[23rem]:text-5xl sm:text-4xl md:text-5xl lg:text-6xl",
                _ => "text-3xl min-[23rem]:text-4xl sm:text-3xl md:text-4xl lg:text-5xl",
            };
            p![
                C!["leading-none tracking-tight text-ink", size],
                view_native_name(lang)
            ]
        }
        None => p![
            C!["text-2xl leading-tight text-faint xl:text-3xl"],
            "Not enough text to tell"
        ],
    }
}

/// English name and script.
fn view_caption(detection: &Detection) -> Node<Msg> {
    let text = match &detection.info {
        Some(info) => {
            let (lang, script) = (info.lang().eng_name(), info.script());
            if lang == script.name() {
                format!("{}, in its own script", lang)
            } else {
                format!("{}, {} script", lang, script.name())
            }
        }
        None => "Try a few words".to_string(),
    };
    p![C!["text-base text-soft"], text]
}

fn view_confidence(info: Option<&Info>) -> Node<Msg> {
    let percent = info.map_or(0, |info| (info.confidence() * 100.0).round() as u32);
    let verdict = match info {
        Some(info) if info.is_reliable() => "Reliable",
        Some(_) => "Not reliable yet",
        None => "No match",
    };
    div![
        div![
            C!["flex items-baseline justify-between text-sm"],
            span![
                C!["text-soft"],
                "Confidence ",
                span![C!["tabular-nums text-ink"], format!("{}%", percent)]
            ],
            span![C!["text-soft"], verdict],
        ],
        div![
            C!["relative mt-2 h-1.5 overflow-hidden rounded-xs bg-line"],
            div![
                C!["absolute inset-0 origin-left bg-ink transition-transform duration-300 ease-settle"],
                style! { St::Transform => format!("scaleX({})", f64::from(percent) / 100.0) },
            ],
            // The threshold of `is_reliable`
            div![
                C!["absolute inset-y-0 w-0.5 bg-needle"],
                style! { St::Left => unit!(RELIABLE_PERCENT, %) },
            ],
        ],
    ]
}

fn view_dial(dial: &Dial, detection: &Detection) -> Node<Msg> {
    // Without a match the needle rests at the left end of the scale.
    let needle = detection
        .lang()
        .and_then(|lang| dial.position(lang))
        .unwrap_or(0.0);

    div![
        C!["relative overflow-clip rounded-2xl bg-dial py-3"],
        attrs! { At::Role => "group", At::AriaLabel => "Languages. Pick one to load a sample text" },
        // The needle is behind the names, so that it does not strike them through.
        div![
            C!["dial-needle pointer-events-none absolute inset-y-0 right-4 left-36 transition-transform duration-500 ease-settle"],
            style! { St::Transform => format!("translateX({}%)", needle) },
            attrs! { At::AriaHidden => "true" },
            div![C!["h-full w-0.5 -translate-x-1/2 bg-needle"]],
        ],
        dial.bands.iter().map(|band| view_band(band, detection)),
    ]
}

fn view_band(band: &Band, detection: &Detection) -> Node<Msg> {
    let is_active = band
        .stations
        .iter()
        .any(|station| Some(station.lang) == detection.lang());
    div![
        C!["relative mr-4 ml-36 h-12"],
        div![
            C![
                "absolute top-3 right-full w-36 pl-6 text-sm leading-6 transition-colors duration-200",
                if is_active { "text-print" } else { "text-print-faint" },
            ],
            &band.label
        ],
        div![C!["dial-scale absolute inset-x-0 top-0 h-2"]],
        band.stations
            .iter()
            .map(|station| view_station(station, detection)),
    ]
}

fn view_station(station: &Station, detection: &Detection) -> Node<Msg> {
    let lang = station.lang;
    let is_tuned = detection.lang() == Some(lang);
    button![
        C![
            "station group absolute top-0 flex h-full -translate-x-1/2 cursor-pointer flex-col items-center px-0.5 outline-none",
            if is_tuned { "is-tuned" } else { "" },
        ],
        style! {
            St::Left => unit!(station.x, %),
            "--score" => format!("{:.0}%", detection.scores.get(lang) * 100.0),
        },
        attrs! {
            At::Type => "button",
            At::Title => lang.eng_name(),
            At::AriaLabel => format!("{}, load a sample text", lang.eng_name()),
        },
        ev(Ev::Click, move |_| Msg::Tune(lang)),
        span![C!["station-tick h-2.5 w-0.5"]],
        span![
            C!["station-name mt-0.5 rounded-sm px-1.5 text-sm leading-6 whitespace-nowrap group-focus-visible:outline-2 group-focus-visible:outline-offset-2 group-focus-visible:outline-print"],
            view_native_name(lang)
        ],
    ]
}

/// The name of a language in its own script.
pub fn view_native_name(lang: Lang) -> Node<Msg> {
    span![
        C!["font-names"],
        attrs! { At::Custom("dir".into()) => "auto" },
        lang.name()
    ]
}
