//! What the same detection looks like in Rust.

use super::heading;
use crate::{Detection, Msg};
use seed::{prelude::*, *};

/// How much of the text is quoted.
const QUOTE_LENGTH: usize = 32;

pub fn view(detection: &Detection) -> Node<Msg> {
    let mut quote: String = detection
        .text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if quote.chars().count() > QUOTE_LENGTH {
        quote = quote.chars().take(QUOTE_LENGTH).collect::<String>();
        quote = format!("{}…", quote.trim_end());
    }

    let call = |name: &str, value: String| {
        div![
            C!["flex"],
            span![C!["w-40 shrink-0 sm:w-52"], format!("info.{}()", name)],
            span![C!["text-tuned"], value],
        ]
    };
    let results = match &detection.info {
        Some(info) => vec![
            call("lang", format!("Lang::{:?}", info.lang())),
            call("script", format!("Script::{:?}", info.script())),
            call("confidence", format!("{:?}", round(info.confidence()))),
            call("is_reliable", info.is_reliable().to_string()),
        ],
        None => vec![div![C!["text-tuned"], "None"]],
    };
    let binding = match &detection.info {
        Some(_) => ("let info = ", ".unwrap();"),
        None => ("", ""),
    };

    section![
        C!["mt-20 grid gap-x-12 gap-y-8 lg:mt-28 lg:grid-cols-12"],
        div![
            C!["lg:col-span-4"],
            heading(
                "The same answer in Rust",
                vec![
                    plain!["One function call. It returns "],
                    code![C!["font-mono text-[0.9375rem] text-ink"], "None"],
                    plain![" when there is not enough text to tell."],
                ],
            )
        ],
        div![
            C!["overflow-x-auto rounded-2xl bg-panel p-6 font-mono text-sm leading-7 text-ink lg:col-span-8 lg:p-8"],
            div![span![C!["text-faint"], "use "], "whatlang::detect;"],
            div![
                C!["mt-4 whitespace-pre"],
                span![C!["text-faint"], binding.0],
                "detect(",
                bdi![
                    C!["block truncate pl-8 font-names text-soft sm:inline sm:pl-0"],
                    format!("\"{}\"", quote)
                ],
                ")",
                binding.1,
            ],
            div![C!["mt-4"], results],
        ],
    ]
}

fn round(confidence: f64) -> f64 {
    (confidence * 10_000.0).round() / 10_000.0
}
