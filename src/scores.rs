//! How strongly the text points to each language, relative to the other candidates.

use std::collections::HashMap;
use whatlang::dev::{Lang, RawInfo, RawLangInfo};

pub struct Scores(HashMap<Lang, f64>);

impl Scores {
    pub fn new(raw_info: &RawInfo) -> Self {
        let scores = match &raw_info.lang_info {
            None => HashMap::new(),
            Some(RawLangInfo::OneScript(lang)) | Some(RawLangInfo::Mandarin(lang)) => {
                HashMap::from([(*lang, 1.0)])
            }
            Some(RawLangInfo::MultiScript(combined)) => relative(&combined.scores),
        };
        Self(scores)
    }

    /// From 0.0 (not a candidate) to 1.0 (the best candidate).
    pub fn get(&self, lang: Lang) -> f64 {
        self.0.get(&lang).copied().unwrap_or(0.0)
    }
}

/// The raw scores of all candidates are close to each other, so they are stretched to 0.0..=1.0 and
/// squared to make the front runners stand out.
fn relative(scores: &[(Lang, f64)]) -> HashMap<Lang, f64> {
    let max = scores.iter().map(|s| s.1).fold(0.0, f64::max);
    let min = scores.iter().map(|s| s.1).fold(max, f64::min);
    let range = (max - min).max(f64::EPSILON);
    scores
        .iter()
        .map(|&(lang, score)| (lang, ((score - min) / range).powi(2)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use whatlang::dev::raw_detect;

    #[test]
    fn the_best_candidate_scores_one() {
        let raw_info = raw_detect("Всі люди народжуються вільними і рівними у своїй гідності");
        let scores = Scores::new(&raw_info);
        assert_eq!(scores.get(Lang::Ukr), 1.0);
        assert!(scores.get(Lang::Rus) < 1.0);
        assert_eq!(scores.get(Lang::Eng), 0.0);
    }

    #[test]
    fn a_script_with_one_language_has_one_candidate() {
        let scores = Scores::new(&raw_detect("ყოველი ადამიანი იბადება თავისუფალი"));
        assert_eq!(scores.get(Lang::Kat), 1.0);
        assert_eq!(scores.get(Lang::Hye), 0.0);
    }

    #[test]
    fn no_text_has_no_candidates() {
        assert_eq!(Scores::new(&raw_detect("")).get(Lang::Eng), 0.0);
    }
}
