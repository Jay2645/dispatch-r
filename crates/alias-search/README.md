# alias-search

Searches a list with a few typed words, even if a word has a small typing
mistake. The crate also finds the other names of a railroad, a place, or
anything else that has more than one name:

```rust
use alias_search::OtherNames;

let names = OtherNames::new([["ATSF", "Santa Fe"], ["SP", "Espee"]]);
assert_eq!(names.of("santa fe"), ["ATSF"]);
```

To search with the other names, add the names from `OtherNames::of` to the
texts of each entry. Then "santa fe" finds the entry with "ATSF":

```rust
use alias_search::{OtherNames, SearchList};

let names = OtherNames::new([["ATSF", "Santa Fe"], ["SP", "Espee"]]);
let entries = [["ATSF", "boxcar"], ["SP", "flatcar"]];
let list = SearchList::new(entries.map(|texts| {
    let mut all = texts.to_vec();
    all.extend(texts.iter().flat_map(|text| names.of(text)));
    all
}));
assert_eq!(list.find("santa fe"), [0]);
assert_eq!(list.find("espee flatcra"), [1]);
```

The crate works only with text. It never opens a file or uses the network.

## How names are compared

The crate compares the words in each name.

- Capitals and accents do not matter. "lodz" matches "Łódź", and "орел" matches
  "Орёл". Chinese characters stay as they are.
- Spaces, hyphens, and most other symbols separate words. A new word also starts
  where a letter meets a digit. "SD40-2", "SD 40-2", and "SD-40-2" all have the
  words `sd`, `40`, and `2`. People write the same locomotive model in all three
  ways, so the crate splits "SD40" to make them match.
- Periods, apostrophes, and `&` join letters. "B. & O.", "B&O", and "BO" match.
  "C. & N. W." matches "C&NW".
- Numbers never join. "Track 3&4" does not match "Track 34".

## How a search works

The search splits the typed text at each space. Initials around an `&`, such as
"B & O" and "C. & N. W.", stay together as one part. An entry must have every
part. The words of a part such as "SD40-2" must be next to each other in the
entry. The search lists entries in this order:

1. Whole words. "boxcar" also finds "Box Car".
2. The start of a word. "boxc" finds "Boxcar" and also "Box Car".
3. The middle or end of a word. The search looks there only for a part that is
   one word with at least two letters or digits. One Chinese character is also
   enough. "car" finds "Boxcar".

If no entry has a part as it is typed, the search allows small typing mistakes.
"boxcat" finds "Boxcar", but not "Box Car". The part must be one word with at
least 5 letters and no digits. A word of 5 to 8 letters may have one mistake,
and a longer word may have two. The word can be unfinished. "pensyl" finds
"Pennsylvania". If a person types "flatcra", the search ranks "Flatcar" and
"Flatcars" the same.

## Dependencies

[deunicode](https://crates.io/crates/deunicode) turns the letters of most
alphabets into the letters a to z. The deunicode crate uses `unsafe` code in
four small places. We compared deunicode with three other crates:

- [unidecode](https://crates.io/crates/unidecode) 0.3.0 does the same job with
  no `unsafe` code, but was released in 2016. The deunicode crate reads over
  2,000 letters and digits that unidecode 0.3.0 cannot read, including some
  Burmese, Tibetan, and Khmer characters.
- [any_ascii](https://crates.io/crates/any_ascii) does the same job, and uses
  `unsafe` code in three places.
- [unicode-normalization](https://crates.io/crates/unicode-normalization) also
  uses `unsafe` code, and it only removes accents. It cannot turn "ø", "ł", or
  the Cyrillic alphabet into plain letters.

[strsim](https://crates.io/crates/strsim) counts typing mistakes. It counts two
swapped letters as one mistake, and has no `unsafe` code.

We also tried [charabia](https://crates.io/crates/charabia),
[tantivy](https://crates.io/crates/tantivy), and
[unicode-segmentation](https://crates.io/crates/unicode-segmentation). These
crates split "B&O" into two words, but keep "SD40" as one word. We want "B&O" as
one word and "SD40" as two, so we wrote our own code to split names.

We compared two search crates.
[simsearch](https://crates.io/crates/simsearch) also lists entries that have only
one of the typed words. By default,
[nucleo-matcher](https://crates.io/crates/nucleo-matcher) finds "ATSF" in any
text that has those four letters in that order. The other types of search in
nucleo-matcher find nothing if a word has a typing mistake.
