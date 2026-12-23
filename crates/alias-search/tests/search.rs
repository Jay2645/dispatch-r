//! These tests search a list the way a person types.

use alias_search::SearchList;

// Each entry has one text. Each row has a query and the entries that it finds.
fn check(texts: &[&str], rows: &[(&str, &[usize])]) {
    let list = SearchList::new(texts.iter().map(|text| [text]));

    for (query, expected) in rows {
        assert_eq!(list.find(query), *expected, "{query:?} in {texts:?}");
    }
}

// Checks that each query finds the entries in `expected`.
fn check_same(texts: &[&str], queries: &[&str], expected: &[usize]) {
    let rows: Vec<_> = queries.iter().map(|query| (*query, expected)).collect();
    check(texts, &rows);
}

#[test]
fn locomotive_models_match_with_or_without_separators() {
    let models = ["SD40-2", "SD 40-2", "SD40 4021", "2821", "2-8-2"];
    check_same(&models, &["SD40-2", "SD 40-2"], &[0, 1]);
    check(&models, &[("2-8-2", &[4])]);
    check_same(&["F-7", "F 7", "F7"], &["F-7", "F 7", "F7"], &[0, 1, 2]);
    check_same(&["Shelf 3", "Shelf-3"], &["Shelf-3"], &[0, 1]);
    check_same(&["SD40"], &["SD 4"], &[0]);
}

#[test]
fn the_texts_of_an_entry_are_not_joined_to_each_other() {
    assert_eq!(SearchList::new([["SD", "40"]]).find("SD40"), [0; 0]);
}

#[test]
fn part_of_a_word_matches_but_not_across_a_separator() {
    let numbers = ["4821-1", "123-42-10", "123-42-1", "123-42", "123-42-2"];
    check(
        &numbers,
        &[
            ("48211", &[]),
            ("342", &[]),
            ("99-3", &[]),
            ("123-42-1", &[2, 1]),
            ("42", &[1, 2, 3, 4]),
            ("23", &[1, 2, 3, 4]),
        ],
    );
    check(&["4 2", "4 21"], &[("42", &[]), ("421", &[])]);
    check(&["bar", "ant"], &[("a", &[1])]);
}

#[test]
fn words_match_in_any_alphabet_with_or_without_accents() {
    check(&["東京", "動京"], &[("東京", &[0]), ("京", &[0, 1])]);
    check_same(&["Орёл", "Орел"], &["Орел", "Орёл"], &[0, 1]);
    check(
        &["Łódź", "Köln", "Ko\u{308}ln"],
        &[("Lodz", &[0]), ("Koln", &[1, 2])],
    );
}

#[test]
fn small_mistakes_are_forgiven_only_if_nothing_else_matches() {
    check(
        &["stack car", "stock car"],
        &[("stock", &[1]), ("stokc", &[1]), ("sotck", &[1])],
    );
    let roads = ["Baltimore & Ohio", "Pennsylvania", "ATSF"];
    check(
        &roads,
        &[("Baltimro", &[0]), ("Pensyl", &[1]), ("atfs", &[])],
    );
    check(&roads, &[("Pensylvna", &[1]), ("Pensylvaia", &[1])]);
    check(&roads, &[("Pnesylvna", &[]), ("Blatimro", &[])]);
    check(&["Flatcar"], &[("flatccar", &[0]), ("flattccar", &[0])]);
    check(&["shelf", "flatcar"], &[("shelf-flatcra", &[])]);
}

#[test]
fn ampersands_join_letters_but_separate_digits() {
    check_same(
        &["B & O", "B. & O.", "B&O"],
        &["B & O", "B. & O.", "B&O"],
        &[0, 1, 2],
    );
    check(
        &["C&NW", "Chicago", "A. T. & S. F."],
        &[("C. & N. W.", &[0]), ("C & NW", &[0]), ("ATSF", &[2])],
    );
    check(
        &["Track 3&4", "Track 1 & 2", "Track 3..4"],
        &[("Track 4", &[0, 2]), ("Track 34", &[]), ("Track 12", &[])],
    );
}

#[test]
fn words_written_apart_match_words_written_together() {
    check(
        &["Boxcar", "Box Car"],
        &[("boxcar", &[0, 1]), ("box car", &[1, 0]), ("boxcat", &[0])],
    );
    check(&["box tar", "car"], &[("boxcar", &[])]);
}

#[test]
fn typing_boxc_finds_box_car_and_boxcar() {
    let cars = ["box carts", "box car", "boxcar"];
    check(&cars, &[("boxc", &[0, 1, 2]), ("boxca", &[0, 1, 2])]);
    check(&cars, &[("boxcar", &[1, 2, 0])]);
}

#[test]
fn the_parts_without_a_mistake_decide_the_order() {
    let cars = ["boxcars flatcar", "boxcar flatcar"];
    check(
        &cars,
        &[("boxcar flatcra", &[1, 0]), ("boxcar flatcar", &[1, 0])],
    );
    check(&["Flatcars", "Flatcar"], &[("flatcra", &[0, 1])]);
}

#[test]
fn a_whole_word_ranks_above_a_part_of_a_word() {
    check(
        &["boxcar yard", "box yard", "box"],
        &[("box yard", &[1, 0])],
    );
    check(&["box carry", "boxcar", "car"], &[("car", &[2, 0, 1])]);
}

#[test]
fn an_empty_query_finds_every_entry_in_order() {
    check(&["b", "a", "c"], &[("", &[0, 1, 2]), (" - ", &[0, 1, 2])]);
}
