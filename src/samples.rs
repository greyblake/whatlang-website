//! One sample text per language, so the dial can be tuned to any of them.
//!
//! The texts are Article 1 of the Universal Declaration of Human Rights. The only exception is
//! Odia, which comes from the whatlang test suite.

use whatlang::dev::Lang;

/// Lines of `<language code>\t<text>`.
const SAMPLES: &str = include_str!("samples.tsv");

pub fn find(lang: Lang) -> Option<&'static str> {
    SAMPLES
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .find(|(code, _)| *code == lang.code())
        .map(|(_, text)| text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use whatlang::dev::detect;

    #[test]
    fn every_language_has_a_sample_that_is_detected_reliably() {
        for &lang in Lang::all() {
            let text = find(lang).unwrap_or_else(|| panic!("no sample for {}", lang.code()));
            let info = detect(text).unwrap();
            assert_eq!(info.lang(), lang);
            assert!(info.is_reliable(), "{} is not reliable", lang.code());
        }
    }
}
