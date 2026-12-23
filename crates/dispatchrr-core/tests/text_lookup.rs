//! These tests load made-up text files. The Polish plural forms are from the
//! [Unicode CLDR](https://cldr.unicode.org/) plural rules.

use std::error::Error;

use dispatchrr_core::{FluentArgs, LanguageIdentifier, TextFile, TextLookup};

const ENGLISH: TextFile = TextFile {
    language: "en-US",
    path: "en-US/shop.ftl",
    text: "
-bad-order = bad order
shop-title = Shop
shop-mark = Mark { $car } as a { -bad-order }
shop-count = { NUMBER($count) ->
    [one] car
   *[other] cars
}
",
};

const POLISH: TextFile = TextFile {
    language: "pl",
    path: "pl/shop.ftl",
    text: "
shop-mark = Oznacz { $car } jako { -bad-order }
shop-count = { $count ->
    [one] wagon
    [few] wagony
   *[many] wagonów
}
",
};

const GERMAN: TextFile = TextFile {
    language: "de",
    path: "de/shop.ftl",
    text: "shop-title = Werkstatt",
};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

fn message(languages: &str, key: &str, args: &FluentArgs<'_>) -> TestResult<String> {
    let british = TextFile {
        language: "en-GB",
        ..POLISH
    };
    let texts = TextLookup::new(&[ENGLISH, POLISH, GERMAN, british])?;
    let tags = languages.split(' ').map(str::parse);
    let languages: Vec<LanguageIdentifier> = tags.collect::<Result<_, _>>()?;
    Ok(texts.message(&languages, key, args)?)
}

fn shop_title(languages: &str) -> TestResult<String> {
    message(languages, "shop-title", &FluentArgs::new())
}

fn count_cars(language: &str, count: i32) -> TestResult<String> {
    let mut args = FluentArgs::new();
    args.set("count", count);
    message(language, "shop-count", &args)
}

#[test]
fn a_message_uses_the_plural_forms_of_its_language() -> TestResult {
    assert_eq!(count_cars("en-US", 1)?, "car");
    assert_eq!(count_cars("en-US", 3)?, "cars");
    assert_eq!(count_cars("pl", 1)?, "wagon");
    assert_eq!(count_cars("pl", 3)?, "wagony");
    assert_eq!(count_cars("pl", 5)?, "wagonów");
    Ok(())
}

#[test]
fn a_message_that_is_not_translated_is_never_in_english() {
    let german = count_cars("de en-US", 3).unwrap_err().to_string();
    assert_eq!(german, "message shop-count is not translated");
    let british = shop_title("en-GB en-US").unwrap_err().to_string();
    assert_eq!(british, "message shop-title is not translated");
    assert!(shop_title("fr").is_err());
}

#[test]
fn a_person_sees_the_first_language_that_is_loaded() -> TestResult {
    assert_eq!(shop_title("de-AT en-US")?, "Werkstatt");
    assert_eq!(shop_title("fr de en-US")?, "Werkstatt");
    assert_eq!(shop_title("fr en-US de")?, "Shop");
    Ok(())
}

#[test]
fn values_and_terms_fill_a_message() -> TestResult {
    let mut args = FluentArgs::new();
    args.set("car", "ATSF 2650");

    // Fluent adds an invisible character before and after each value.
    let expected = "Mark \u{2068}ATSF 2650\u{2069} as a bad order";
    assert_eq!(message("en-US", "shop-mark", &args)?, expected);
    let error = message("pl", "shop-mark", &args).unwrap_err().to_string();
    assert!(error.contains("-bad-order"), "{error}");
    Ok(())
}

#[test]
fn a_missing_message_and_an_empty_gap_are_errors() {
    let message_error = |key| message("en-US", key, &FluentArgs::new()).unwrap_err();

    let missing = message_error("shop-door").to_string();
    assert_eq!(missing, "message shop-door is not translated");
    let incomplete = message_error("shop-mark").to_string();
    assert!(
        incomplete.starts_with("message shop-mark: "),
        "{incomplete}"
    );
    assert!(incomplete.contains("$car"), "{incomplete}");
}

#[test]
fn the_files_of_two_crates_share_one_language() -> TestResult {
    let yard = TextFile {
        path: "en-US/yard.ftl",
        text: "yard-mark = Track for a { -bad-order }",
        ..ENGLISH
    };
    let texts = TextLookup::new(&[yard, ENGLISH])?;
    assert_eq!(format!("{texts:?}"), r#"{"en-US"}"#);

    let text = texts.message(&["en-US".parse()?], "yard-mark", &FluentArgs::new());
    assert_eq!(text?, "Track for a bad order");
    Ok(())
}

#[test]
fn a_file_with_a_mistake_does_not_load() {
    let load_error = |file| TextLookup::new(&[ENGLISH, file]).unwrap_err().to_string();

    let broken = TextFile {
        text: "yard-title = Yard\nyard-track Track\n",
        path: "en-US/yard.ftl",
        ..ENGLISH
    };
    let error = load_error(broken);
    assert!(error.starts_with("en-US/yard.ftl: line 2: "), "{error}");

    let repeated = TextFile {
        text: "shop-title = Yard",
        ..broken
    };
    let error = load_error(repeated);
    assert!(error.starts_with("en-US/yard.ftl: "), "{error}");
    assert!(error.contains("shop-title"), "{error}");

    let wrong_tag = TextFile {
        language: "not a language",
        ..ENGLISH
    };
    assert!(load_error(wrong_tag).contains("not a language"));
}
