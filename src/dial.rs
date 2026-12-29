//! The layout of the dial: which language is printed where.
//!
//! It is derived from the languages and scripts whatlang supports, so a new language appears on the
//! dial as soon as the dependency is updated.

use whatlang::dev::{Lang, Script};

/// Roughly how many characters fit on one band.
const BAND_CAPACITY: usize = 176;
/// Space between two names, in characters.
const NAME_GAP: usize = 3;

/// What the languages of a band have in common.
#[derive(Clone, Copy)]
enum Group {
    Latin,
    /// Scripts that several languages are written in, like Cyrillic
    SharedScripts,
    /// Scripts that belong to one language, like Georgian
    OwnScript,
}

pub struct Band {
    /// Empty if the band continues the previous one.
    pub label: String,
    pub stations: Vec<Station>,
}

pub struct Station {
    pub lang: Lang,
    /// Position on the band in percent.
    pub x: f64,
}

pub struct Dial {
    pub bands: Vec<Band>,
}

impl Dial {
    pub fn new() -> Self {
        let mut latin = Script::Latin.langs().to_vec();
        latin.sort_by_key(|lang| sort_key(*lang));

        let mut shared = vec![];
        let mut own = vec![];
        for script in Script::all().iter().filter(|s| **s != Script::Latin) {
            let langs = script.langs();
            let group = if langs.len() > 1 {
                &mut shared
            } else {
                &mut own
            };
            for lang in langs {
                // Japanese is listed twice, for Hiragana and Katakana.
                if !group.contains(lang) {
                    group.push(*lang);
                }
            }
        }

        let mut bands = vec![];
        bands.extend(split_into_bands(Group::Latin, &latin));
        bands.extend(split_into_bands(Group::SharedScripts, &shared));
        bands.extend(split_into_bands(Group::OwnScript, &own));
        Self { bands }
    }

    pub fn position(&self, lang: Lang) -> Option<f64> {
        self.bands
            .iter()
            .flat_map(|band| &band.stations)
            .find(|station| station.lang == lang)
            .map(|station| station.x)
    }
}

/// Čeština belongs next to Català, not after Türkçe.
fn sort_key(lang: Lang) -> String {
    lang.name().to_lowercase().replace('č', "c")
}

/// Width of a name in characters of the Latin script. Other scripts need more room.
fn width(lang: Lang) -> usize {
    let chars = lang.name().chars().count();
    let chars = match lang.name().chars().max() {
        Some(c) if c >= '\u{530}' => chars * 3 / 2,
        Some(c) if c >= '\u{400}' => chars * 5 / 4,
        _ => chars,
    };
    chars.max(4) + NAME_GAP
}

fn split_into_bands(group: Group, langs: &[Lang]) -> Vec<Band> {
    let total: usize = langs.iter().map(|lang| width(*lang)).sum();
    let bands_count = (total + BAND_CAPACITY - 1) / BAND_CAPACITY;

    let mut chunks: Vec<Vec<Lang>> = vec![vec![]; bands_count];
    let mut offset = 0;
    for lang in langs {
        let middle = offset + width(*lang) / 2;
        chunks[middle * bands_count / total].push(*lang);
        offset += width(*lang);
    }

    chunks
        .into_iter()
        .enumerate()
        .map(|(i, langs)| Band {
            label: match group {
                Group::Latin => format!(
                    "Latin {}–{}",
                    initial(langs[0]),
                    initial(langs[langs.len() - 1])
                ),
                Group::SharedScripts if i == 0 => "Shared scripts".to_string(),
                Group::OwnScript if i == 0 => "Own script".to_string(),
                _ => String::new(),
            },
            stations: place(&langs),
        })
        .collect()
}

fn initial(lang: Lang) -> String {
    sort_key(lang)
        .chars()
        .take(1)
        .collect::<String>()
        .to_uppercase()
}

/// Longer names get more room, so stations are spaced unevenly like on a real dial.
fn place(langs: &[Lang]) -> Vec<Station> {
    let total: usize = langs.iter().map(|lang| width(*lang)).sum();
    let mut offset = 0;
    langs
        .iter()
        .map(|&lang| {
            let middle = offset as f64 + width(lang) as f64 / 2.0;
            offset += width(lang);
            Station {
                lang,
                x: 100.0 * middle / total as f64,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_is_on_the_dial_exactly_once() {
        let dial = Dial::new();
        let stations = || dial.bands.iter().flat_map(|band| &band.stations);
        assert_eq!(stations().count(), Lang::all().len());
        for lang in Lang::all() {
            assert_eq!(stations().filter(|s| s.lang == *lang).count(), 1);
        }
    }

    #[test]
    fn stations_go_from_left_to_right() {
        for band in Dial::new().bands {
            assert!(!band.stations.is_empty());
            assert!(band.stations.windows(2).all(|pair| pair[0].x < pair[1].x));
            assert!(band.stations.iter().all(|s| s.x > 0.0 && s.x < 100.0));
        }
    }
}
