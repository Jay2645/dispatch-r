# alias-search

Finds the other names of a railroad, a place, or anything else that has more
than one name:

```rust
use alias_search::OtherNames;

let names = OtherNames::new([["ATSF", "Santa Fe"], ["SP", "Espee"]]);
assert_eq!(names.of("santa fe"), ["ATSF"]);
```

The crate works only with text. It never opens a file or uses the network.

## How names are compared

The crate compares the words in each name.

- Capitals and accents do not matter. "lodz" matches "Łódź", and "орел" matches
  "Орёл". Chinese characters stay as they are.
- Spaces, hyphens, and most other symbols separate words. A new word also starts
  where a letter meets a digit. "SD40-2", "SD 40-2", and "SD-40-2" all have the
  words `sd`, `40`, and `2`.
- Periods, apostrophes, and `&` join letters. "B. & O.", "B&O", and "BO" match.
  "C. & N. W." matches "C&NW".
- Numbers never join. "Track 3&4" does not match "Track 34".

## Dependencies

[deunicode](https://crates.io/crates/deunicode) turns the letters of most
alphabets into the letters a to z. The deunicode crate uses `unsafe` code in
four small places. We did not choose
[unicode-normalization](https://crates.io/crates/unicode-normalization), because
it only removes accents. It cannot turn "ø", "ł", or the Cyrillic alphabet into
plain letters.

We also tried [charabia](https://crates.io/crates/charabia),
[tantivy](https://crates.io/crates/tantivy), and
[unicode-segmentation](https://crates.io/crates/unicode-segmentation). These
crates split "B&O" into two words, but keep "SD40" as one word. We want "B&O" as
one word and "SD40" as two, so we wrote our own code to split names.
