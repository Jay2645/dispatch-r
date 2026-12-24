//! Measures the work it takes to make and search a list of 18,000 entries. Each
//! entry has 10 made-up texts. [Gungraun](https://github.com/gungraun/gungraun)
//! counts the instructions that the processor runs. A slow or busy computer
//! gives almost the same count as a fast one.
#![expect(
    missing_docs,
    reason = "Gungraun's macros make public items without doc comments"
)]

use alias_search::SearchList;
use gungraun::prelude::*;
use gungraun::{Callgrind, EventKind};

const ENTRIES: usize = 18_000;
const TEXTS_PER_ENTRY: usize = 10;
const SYLLABLES: [&str; 16] = [
    "ka", "lo", "mi", "ra", "ten", "wix", "sul", "dan", "pe", "gri", "bo", "fan", "ul", "zer",
    "hi", "nor",
];

/// Fails a benchmark that runs more instructions than its limit. The limit is
/// in millions. A new compiler can change the number of instructions a little.
/// The limits below leave about 25% to spare.
fn at_most(million_instructions: u64) -> LibraryBenchmarkConfig {
    let mut callgrind = Callgrind::default();
    callgrind.hard_limits([(EventKind::Ir, million_instructions * 1_000_000)]);
    let mut config = LibraryBenchmarkConfig::default();
    config.tool(callgrind);
    config
}

/// Makes a word of three syllables, such as `kalomi`.
fn made_up_word(number: usize) -> String {
    let digits = [number, number / 16, number / 256];
    let syllables = digits.map(|digit| SYLLABLES.get(digit % 16).copied().unwrap_or_default());
    syllables.concat()
}

fn made_up_text(entry: usize, text: usize) -> String {
    let seed = entry * TEXTS_PER_ENTRY + text;

    match text % 4 {
        0 => format!("{} {}-{}", made_up_word(seed), seed % 97, seed % 7),
        1 => (seed % 50_000).to_string(),
        2 => format!(
            "{} {} {}",
            made_up_word(seed / 3),
            made_up_word(seed / 7),
            seed % 5
        ),
        _ => made_up_word(seed * 31),
    }
}

fn made_up_entries() -> Vec<Vec<String>> {
    let texts = |entry| {
        (0..TEXTS_PER_ENTRY)
            .map(|text| made_up_text(entry, text))
            .collect()
    };
    (0..ENTRIES).map(texts).collect()
}

/// Makes the list and a query to search it with. Entry 5000 has the text
/// `fanlolo danhifan 2`. The query is the same text with a typing mistake in
/// the second word. The search must still find entry 5000.
fn list_and_query() -> (SearchList, &'static str) {
    let list = SearchList::new(made_up_entries());
    let query = "fanlolo danhifna 2";
    assert_eq!(list.find(query), [5000]);
    (list, query)
}

#[library_benchmark(config = at_most(2325))]
#[bench::eighteen_thousand_entries(made_up_entries())]
fn make_the_list(entries: Vec<Vec<String>>) -> SearchList {
    SearchList::new(entries)
}

#[library_benchmark(config = at_most(128))]
#[bench::three_words_with_a_mistake(list_and_query())]
fn find_three_words_with_a_mistake(input: (SearchList, &'static str)) -> (SearchList, Vec<usize>) {
    let (list, query) = input;
    let found = list.find(query);
    // We return the list so that the benchmark does not count the work of
    // freeing its memory.
    (list, found)
}

library_benchmark_group!(name = list; benchmarks = make_the_list, find_three_words_with_a_mistake);
main!(library_benchmark_groups = list);
