//! The dial of small screens: all languages on one rotating drum behind a window.
//!
//! The drum has no ends, after the last language comes the first one again. That is why its position
//! is not limited to the number of languages: position 71 of 70 is the second language, one full turn
//! later.

use crate::dial::Dial;
use whatlang::dev::Lang;

/// How many rows are visible above and below the needle, with one to spare.
const MARGIN: i32 = 5;

pub struct Drum {
    langs: Vec<Lang>,
    position: i32,
    is_tuned: bool,
}

impl Drum {
    pub fn new(dial: &Dial) -> Self {
        let stations = dial.bands.iter().flat_map(|band| &band.stations);
        Self {
            langs: stations.map(|station| station.lang).collect(),
            position: 0,
            is_tuned: false,
        }
    }

    /// Turn to the language the shortest way round.
    pub fn turn_to(&mut self, lang: Option<Lang>) {
        let index = lang.and_then(|lang| self.langs.iter().position(|l| *l == lang));
        if let Some(index) = index {
            let forward = (index as i32 - self.position).rem_euclid(self.len());
            self.position += if forward > self.len() / 2 {
                forward - self.len()
            } else {
                forward
            };
        }
        self.is_tuned = index.is_some();
    }

    /// The row the needle points to. Without a match it points between two languages.
    pub fn position(&self) -> f64 {
        f64::from(self.position) + if self.is_tuned { 0.0 } else { 0.5 }
    }

    /// Rows with their positions. There are enough of them to never run out during a turn.
    pub fn rows(&self) -> impl Iterator<Item = (i32, Lang)> + '_ {
        let reach = self.len() / 2 + MARGIN;
        (self.position - reach..=self.position + reach)
            .map(move |row| (row, self.langs[row.rem_euclid(self.len()) as usize]))
    }

    pub fn is_visible(&self, row: i32) -> bool {
        (row - self.position).abs() < MARGIN
    }

    fn len(&self) -> i32 {
        self.langs.len() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lang_at(drum: &Drum, position: i32) -> Lang {
        drum.rows().find(|(row, _)| *row == position).unwrap().1
    }

    #[test]
    fn every_language_ends_up_under_the_needle_in_at_most_half_a_turn() {
        let mut drum = Drum::new(&Dial::new());
        for &lang in Lang::all() {
            let before = drum.position;
            drum.turn_to(Some(lang));
            assert_eq!(lang_at(&drum, drum.position), lang);
            assert_eq!(drum.position(), f64::from(drum.position));
            assert!((drum.position - before).abs() <= drum.len() / 2);
        }
    }

    #[test]
    fn the_first_language_follows_the_last_one() {
        let mut drum = Drum::new(&Dial::new());
        let (first, last) = (drum.langs[0], drum.langs[drum.langs.len() - 1]);
        drum.turn_to(Some(last));
        assert_eq!(drum.position, -1);
        drum.turn_to(Some(first));
        assert_eq!(drum.position, 0);
    }

    #[test]
    fn without_a_match_the_needle_points_between_two_languages() {
        let mut drum = Drum::new(&Dial::new());
        drum.turn_to(Some(Lang::Ukr));
        let tuned = drum.position();
        drum.turn_to(None);
        assert_eq!(drum.position(), tuned + 0.5);
    }
}
