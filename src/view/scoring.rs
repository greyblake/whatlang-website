//! What is happening inside of whatlang: the raw scores of every step.

use super::heading;
use crate::{Detection, Msg};
use seed::{prelude::*, *};
use whatlang::dev::{RawCombinedInfo, RawLangInfo, RawScriptInfo};

/// How many rows a list has until all candidates are requested.
const TOP: usize = 8;

struct Row {
    name: String,
    value: String,
    /// Length of the bar, from 0.0 to 1.0
    bar: f64,
}

pub fn view(detection: &Detection, show_all: bool) -> Node<Msg> {
    let raw_info = &detection.raw_info;
    let limit = if show_all { usize::MAX } else { TOP };

    let mut lists = vec![view_scripts(&raw_info.script_info)];
    let mut candidates = 0;
    match &raw_info.lang_info {
        None => {}
        Some(RawLangInfo::OneScript(lang)) => lists.push(view_verdict(format!(
            "Of the languages Whatlang knows, only {} is written in this script. The script alone settles it.",
            lang.eng_name()
        ))),
        Some(RawLangInfo::Mandarin(lang)) => lists.push(view_verdict(format!(
            "Japanese mixes Chinese characters with Hiragana and Katakana, Mandarin does not. Here it is {}.",
            lang.eng_name()
        ))),
        Some(RawLangInfo::MultiScript(combined)) => {
            candidates = combined.scores.len();
            lists.extend(view_combined(combined, limit));
        }
    }

    section![
        C!["mt-20 lg:mt-28"],
        heading(
            "How it decided",
        vec![plain![
            "First the script, which rules out most languages. Then the alphabet and the three-letter sequences of the text are compared with a profile of each candidate. Short texts lean on the alphabet, longer ones on the sequences."
        ]],
        ),
        div![
            div![C!["mt-10 grid gap-x-8 gap-y-12 sm:grid-cols-2 lg:grid-cols-4"], lists],
            IF!(candidates > TOP => button![
                C!["mt-8 h-10 cursor-pointer rounded-lg bg-panel px-4 text-sm text-ink outline-none transition-colors duration-150 hover:bg-well focus-visible:outline-2 focus-visible:outline-ink"],
                attrs! { At::Type => "button" },
                ev(Ev::Click, |_| Msg::ToggleAllCandidates),
                if show_all {
                    format!("Show the top {}", TOP)
                } else {
                    format!("Show all {} candidates", candidates)
                }
            ]),
        ],
    ]
}

fn view_scripts(info: &RawScriptInfo) -> Node<Msg> {
    let total: usize = info.counters.iter().map(|(_, count)| count).sum();
    let rows = info
        .counters
        .iter()
        .filter(|(_, count)| *count > 0)
        .map(|(script, count)| Row {
            name: script.name().to_string(),
            value: count.to_string(),
            bar: ratio(*count as f64, total as f64),
        })
        .collect();
    view_list("Script", "Characters in each script", rows)
}

fn view_combined(info: &RawCombinedInfo, limit: usize) -> Vec<Node<Msg>> {
    let alphabet = &info.alphabet_raw_outcome;
    let best_alphabet_score = alphabet.raw_scores.first().map_or(0, |(_, score)| *score);
    let alphabet_rows = alphabet
        .raw_scores
        .iter()
        .take(limit)
        .map(|(lang, score)| Row {
            name: lang.eng_name().to_string(),
            value: score.to_string(),
            bar: ratio(*score as f64, best_alphabet_score as f64),
        })
        .collect();

    let trigrams = &info.trigram_raw_outcome;
    let trigram_rows = trigrams
        .raw_distances
        .iter()
        .zip(&trigrams.scores)
        .take(limit)
        .map(|((lang, distance), (_, score))| Row {
            name: lang.eng_name().to_string(),
            value: group_thousands(*distance),
            bar: *score,
        })
        .collect();

    let combined_rows = info
        .scores
        .iter()
        .take(limit)
        .map(|(lang, score)| Row {
            name: lang.eng_name().to_string(),
            value: format!("{:.4}", score),
            bar: *score,
        })
        .collect();

    vec![
        view_list(
            "Alphabet",
            "Letters that fit, minus those that do not",
            alphabet_rows,
        ),
        view_list(
            "Trigrams",
            "Distance to the profile, less is closer",
            trigram_rows,
        ),
        view_list(
            "Combined",
            "Both scores, weighted by text length",
            combined_rows,
        ),
    ]
}

fn view_list(title: &str, hint: &str, rows: Vec<Row>) -> Node<Msg> {
    div![
        h3![C!["text-lg text-ink"], title],
        p![C!["mt-1 text-sm text-soft"], hint],
        IF!(rows.is_empty() => p![C!["mt-3 text-sm leading-9 text-faint"], "Nothing to count yet"]),
        ol![
            C!["mt-3"],
            rows.into_iter().enumerate().map(|(i, row)| li![
                C![
                    "relative flex h-9 items-center justify-between border-b border-line text-sm",
                    if i == 0 { "text-ink" } else { "text-soft" },
                ],
                span![row.name],
                span![C!["tabular-nums"], row.value],
                div![
                    C![
                        "absolute inset-x-0 -bottom-px h-0.5 origin-left transition-transform duration-300 ease-settle",
                        if i == 0 { "bg-needle" } else { "bg-faint" },
                    ],
                    style! { St::Transform => format!("scaleX({:.3})", row.bar) },
                ],
            ])
        ],
    ]
}

fn view_verdict(text: String) -> Node<Msg> {
    div![
        C!["sm:col-span-1 lg:col-span-2"],
        h3![C!["text-lg text-ink"], "Language"],
        p![C!["mt-1 max-w-md text-sm leading-relaxed text-soft"], text],
    ]
}

fn ratio(value: f64, max: f64) -> f64 {
    if max > 0.0 {
        value / max
    } else {
        0.0
    }
}

fn group_thousands(number: u32) -> String {
    if number < 1000 {
        number.to_string()
    } else {
        format!("{},{:03}", number / 1000, number % 1000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_group_thousands() {
        assert_eq!(group_thousands(7), "7");
        assert_eq!(group_thousands(18_019), "18,019");
        assert_eq!(group_thousands(90_000), "90,000");
    }
}
