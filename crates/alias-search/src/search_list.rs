//! Searches a list with the words that a person types. The
//! [strsim](https://crates.io/crates/strsim) crate counts typing mistakes.

use std::ops::Range;

use strsim::osa_distance;

use crate::words::{is_chinese, pieces, words};

// A word of 5 to 8 letters may have one typing mistake, and a longer word may
// have two. [Meilisearch](https://www.meilisearch.com/) has the same limits.
const ONE_MISTAKE_FROM: usize = 5;
const TWO_MISTAKES_FROM: usize = 9;

// How well an entry matches the query. The entries with `Whole` come first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    Whole,
    Start,
    Inside,
}

// A typed word can match a pair of words. For `boxca`, the word `first` is
// `box`, and `second` holds the words that start with `ca`, such as `car`.
struct Joined {
    first: usize,
    second: Range<usize>,
    // True if the first word in `second` completes the typed word. For
    // `boxcar`, that word is `car`.
    whole: bool,
}

impl Joined {
    // Takes two words that are next to each other. Returns a rank if they spell
    // the typed word or start with it.
    fn rank(&self, pair: &[usize]) -> Option<Rank> {
        let [first, second] = pair else {
            return None;
        };

        if *first != self.first || !self.second.contains(second) {
            return None;
        }

        let is_whole = self.whole && *second == self.second.start;
        Some(if is_whole { Rank::Whole } else { Rank::Start })
    }
}

// The words of one text. Each number is a position in `SearchList::words`.
type Positions = Vec<usize>;

/// A list of entries, such as cars. Each entry has one or more texts. The query
/// "flatcra" finds "Flatcar" if no entry has "flatcra".
#[derive(Debug)]
pub struct SearchList {
    // Holds every word in the list once, in alphabetical order.
    words: Vec<String>,
    // Holds the texts of each entry.
    entries: Vec<Vec<Positions>>,
}

impl SearchList {
    /// Takes the texts of each entry, such as `[["ATSF", "28"], ["SP", "40"]]`.
    pub fn new<Texts, Text>(entries: impl IntoIterator<Item = Texts>) -> Self
    where
        Texts: IntoIterator<Item = Text>,
        Text: AsRef<str>,
    {
        let entries: Vec<Vec<Vec<String>>> = entries
            .into_iter()
            .map(|texts| texts.into_iter().map(|text| words(text.as_ref())).collect())
            .collect();
        let mut sorted: Vec<&str> = entries
            .iter()
            .flatten()
            .flatten()
            .map(String::as_str)
            .collect();
        sorted.sort_unstable();
        sorted.dedup();
        let mut list = Self {
            words: sorted.into_iter().map(str::to_owned).collect(),
            entries: Vec::new(),
        };
        list.entries = entries
            .iter()
            .map(|texts| {
                texts
                    .iter()
                    .filter_map(|text| list.positions_of(text))
                    .collect()
            })
            .collect();
        list
    }

    /// Returns the positions of the entries that match. Entries that have every
    /// typed word as a whole word come first. An empty query finds every entry.
    pub fn find(&self, query: &str) -> Vec<usize> {
        let mut worst = vec![Some(Rank::Whole); self.entries.len()];

        for piece in pieces(query) {
            for (worst_rank, rank) in worst.iter_mut().zip(self.rank_entries(&piece)) {
                *worst_rank = worst_rank.zip(rank).map(|(old, new)| old.max(new));
            }
        }

        let ranked = worst.iter().enumerate();
        let mut found: Vec<_> = ranked
            .filter_map(|(position, rank)| Some(((*rank)?, position)))
            .collect();
        found.sort_by_key(|(rank, _)| *rank);
        found.into_iter().map(|(_, position)| position).collect()
    }

    // Ranks every entry for one piece of the query. Allows typing mistakes only
    // if no entry has the piece.
    fn rank_entries(&self, piece: &[String]) -> Vec<Option<Rank>> {
        let Some((typed, before)) = piece.split_last() else {
            return self.no_ranks();
        };
        let Some(before) = self.positions_of(before) else {
            return self.no_ranks();
        };
        let by_spelling = self.rank_by_spelling(typed, &before);

        if !before.is_empty() || by_spelling.iter().any(Option::is_some) {
            return by_spelling;
        }

        self.rank_by_mistakes(typed).unwrap_or(by_spelling)
    }

    // Finds the words in `before`, followed by a word that matches `typed`.
    // Also finds two words such as `box car` if `typed` is `boxcar`.
    fn rank_by_spelling(&self, typed: &str, before: &[usize]) -> Vec<Option<Rank>> {
        let one_word = before.is_empty();
        let by_word: Vec<_> = self
            .words
            .iter()
            .map(|word| word_rank(typed, one_word, word))
            .collect();
        let joined = self.joined_words(typed, before);
        self.rank_texts(before, &by_word, &joined)
    }

    // Finds the words that are close to `typed`. Every such word ranks as
    // `Whole`, so the other parts of the query decide the order. Returns `None`
    // if `typed` is a number or has fewer than 5 letters.
    fn rank_by_mistakes(&self, typed: &str) -> Option<Vec<Option<Rank>>> {
        let allowed = mistakes_allowed(typed.chars().count());

        if allowed == 0 || !is_letters(typed) {
            return None;
        }

        let by_mistakes: Vec<_> = self
            .words
            .iter()
            .map(|word| is_close_to(typed, allowed, word).then_some(Rank::Whole))
            .collect();
        Some(self.rank_texts(&[], &by_mistakes, &[]))
    }

    // Looks for the words in `before`, and then for a matching word right after
    // them. `by_word` has the rank of each matching word. Also looks for the
    // pairs of words in `joined`.
    fn rank_texts(
        &self,
        before: &[usize],
        by_word: &[Option<Rank>],
        joined: &[Joined],
    ) -> Vec<Option<Rank>> {
        let rank_text = |text: &Positions| {
            let pairs = text.windows(2);
            let by_pair = pairs
                .filter_map(|pair| joined.iter().filter_map(|word| word.rank(pair)).min())
                .min();
            [by_pair, rank_words(text, before, by_word)]
                .into_iter()
                .flatten()
                .min()
        };
        let rank_entry = |texts: &Vec<Positions>| texts.iter().filter_map(rank_text).min();
        self.entries.iter().map(rank_entry).collect()
    }

    fn no_ranks(&self) -> Vec<Option<Rank>> {
        vec![None; self.entries.len()]
    }

    // Finds the pairs of words that spell `typed` or start with it, such as
    // `box` and `car` for `boxca`. A number such as 42 must not match 4 and 2.
    fn joined_words(&self, typed: &str, before: &[usize]) -> Vec<Joined> {
        if !before.is_empty() || !is_letters(typed) {
            return Vec::new();
        }

        let splits = typed
            .char_indices()
            .skip(1)
            .map(|(index, _)| typed.split_at(index));
        let known = splits.filter_map(|(first, second)| {
            let second_words = self.words_starting_with(second);
            let whole = self
                .words
                .get(second_words.start)
                .is_some_and(|word| word == second);
            let first = self.position_of(first)?;
            (!second_words.is_empty()).then_some(Joined {
                first,
                second: second_words,
                whole,
            })
        });
        known.collect()
    }

    // The words are in alphabetical order, so the words that start with `start`
    // are next to each other.
    fn words_starting_with(&self, start: &str) -> Range<usize> {
        let first = self.words.partition_point(|word| word.as_str() < start);
        let count = self.words.get(first..).map_or(0, |rest| {
            rest.partition_point(|word| word.starts_with(start))
        });
        first..first + count
    }

    // Returns `None` if a word is not in the list.
    fn positions_of(&self, words: &[String]) -> Option<Positions> {
        words.iter().map(|word| self.position_of(word)).collect()
    }

    fn position_of(&self, word: &str) -> Option<usize> {
        self.words
            .binary_search_by(|known| known.as_str().cmp(word))
            .ok()
    }
}

// Finds the words in `before`, and returns the rank of the word after them.
fn rank_words(text: &[usize], before: &[usize], by_word: &[Option<Rank>]) -> Option<Rank> {
    let ranks = text.windows(before.len() + 1).filter_map(|window| {
        let (last, start) = window.split_last()?;

        if start != before {
            return None;
        }

        by_word.get(*last).copied().flatten()
    });
    ranks.min()
}

// Compares the last word of a piece with `word`. A piece such as `car` can
// match the middle of `word`, but `c` and `SD40-2` cannot. One Chinese
// character can also match there.
fn word_rank(typed: &str, one_word: bool, word: &str) -> Option<Rank> {
    if word == typed {
        return Some(Rank::Whole);
    }

    if word.starts_with(typed) {
        return Some(Rank::Start);
    }

    let long_enough = typed.chars().count() > 1 || typed.chars().any(is_chinese);
    (one_word && long_enough && word.contains(typed)).then_some(Rank::Inside)
}

fn is_letters(word: &str) -> bool {
    word.chars().all(char::is_alphabetic)
}

fn mistakes_allowed(length: usize) -> usize {
    match length {
        0..ONE_MISTAKE_FROM => 0,
        ONE_MISTAKE_FROM..TWO_MISTAKES_FROM => 1,
        _ => 2,
    }
}

// Also compares `typed` with the start of `word`, because the person may still
// be typing.
fn is_close_to(typed: &str, allowed: usize, word: &str) -> bool {
    let length = typed.chars().count();
    let longest = word.chars().count().min(length + allowed);
    let lengths = length.saturating_sub(allowed)..=longest;
    let closest = lengths.map(|start| osa_distance(typed, start_of(word, start)));
    closest.min().is_some_and(|distance| distance <= allowed)
}

// Returns the first `length` characters of `word`.
fn start_of(word: &str, length: usize) -> &str {
    let end = word
        .char_indices()
        .nth(length)
        .map_or(word.len(), |(index, _)| index);
    word.get(..end).unwrap_or(word)
}
