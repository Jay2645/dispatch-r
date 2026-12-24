//! These tests load made-up text files. The Polish plural forms are from the
//! [Unicode CLDR](https://cldr.unicode.org/) plural rules. The number formats
//! are from the CLDR number patterns.

use std::error::Error;

use dispatchrr_core::{FluentArgs, LanguageIdentifier, TextFile, TextLookup};

const ENGLISH: TextFile = TextFile {
    language: "en-US",
    path: "en-US/shop.ftl",
    text: "
-bad-order = bad order
shop-title = Shop
yard-track = Track { $track }
shop-mark = Mark { $car } as a { -bad-order }
shop-count = { NUMBER($count) ->
    [one] car
   *[other] cars
}
shop-words =
    shop
    bad order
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
    text: "
shop-title = Werkstatt
yard-title = Rangierbahnhof
yard-track = Gleis
shop-words =
    werkstatt\u{20}

    lackiererei
",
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
fn a_message_writes_a_number_the_way_its_language_does() -> TestResult {
    // In a long Hindi number, the last three digits make one group. The digits
    // before them are in groups of two. Polish writes all the digits of a
    // four-digit number together. In a longer Polish number, a no-break space
    // separates the thousands.
    let numbers = [
        ("en-US", 1234.0, "1,234"),
        ("en-US", 1_234_567.0, "1,234,567"),
        ("de", 1_234_567.0, "1.234.567"),
        ("de", -0.5, "-0,5"),
        ("pl", 1234.0, "1234"),
        ("pl", 12345.0, "12\u{a0}345"),
        ("hi", 1_234_567.0, "12,34,567"),
    ];

    for (language, number, expected) in numbers {
        let file = TextFile {
            language,
            path: "shop.ftl",
            text: "shop-number = { $number }",
        };
        let mut args = FluentArgs::new();
        args.set("number", number);
        let texts = TextLookup::new(&[file])?;
        let text = texts.message(&[language.parse()?], "shop-number", &args)?;
        assert_eq!(text, expected, "{language}");
    }

    Ok(())
}

#[test]
fn a_message_that_is_not_translated_is_gibberish() -> TestResult {
    assert_eq!(count_cars("de", 3)?, "[ẇaaɠooƞóẇ]");
    assert_eq!(shop_title("fr")?, "[Ẇeeřķşŧaaŧŧ]");
    assert_eq!(shop_title("en-GB en-US")?, "[Ẇeeřķşŧaaŧŧ]");
    let only_german = message("fr en-US", "yard-title", &FluentArgs::new())?;
    assert_eq!(only_german, "[Řaaƞɠieeřƀaaħƞħooƒ]");
    Ok(())
}

#[test]
fn gibberish_stands_out_in_every_alphabet() -> TestResult {
    let russian = TextFile {
        language: "ru",
        path: "ru/shop.ftl",
        text: "shop-title = Мастерская",
    };
    let texts = TextLookup::new(&[russian])?;
    let text = texts.message(&["fr".parse()?], "shop-title", &FluentArgs::new())?;
    assert_eq!(text, "[Мастерская]");
    Ok(())
}

#[test]
fn a_missing_one_letter_label_is_gibberish_too() -> TestResult {
    let english = TextFile {
        language: "en-US",
        path: "en-US/throttle.ftl",
        text: "throttle-forward = F",
    };
    let texts = TextLookup::new(&[english])?;
    let text = texts.message(&["de".parse()?], "throttle-forward", &FluentArgs::new())?;
    assert_eq!(text, "[Ƒ]");
    Ok(())
}

#[test]
fn a_person_sees_the_first_language_that_is_loaded() -> TestResult {
    assert_eq!(shop_title("de-AT en-US")?, "Werkstatt");
    assert_eq!(shop_title("fr de en-US")?, "Werkstatt");
    assert_eq!(shop_title("fr en-US de")?, "Shop");
    Ok(())
}

#[test]
fn a_screen_reader_can_ask_which_language_a_person_sees() -> TestResult {
    let texts = TextLookup::new(&[ENGLISH, GERMAN])?;
    let shown = texts.closest_language(&["pl".parse()?, "de-AT".parse()?]);
    assert_eq!(shown, Some(&"de".parse()?));

    Ok(())
}

#[test]
fn a_message_with_a_term_its_language_lacks_is_gibberish() -> TestResult {
    let mut args = FluentArgs::new();
    args.set("car", "ATSF 2650");

    // Fluent adds an invisible character before and after each value.
    let expected = "[Ḿaařķ ]\u{2068}ATSF 2650\u{2069}[ aaş aa ][ƀaaḓ oořḓeeř]";
    assert_eq!(message("pl", "shop-mark", &args)?, expected);
    Ok(())
}

#[test]
fn a_missing_message_and_an_empty_gap_are_errors() {
    let message_error = |key| message("en-US", key, &FluentArgs::new()).unwrap_err();

    let missing = message_error("shop-door").to_string();
    assert_eq!(missing, "cannot find a message named shop-door");
    let incomplete = message_error("yard-track").to_string();
    assert!(
        incomplete.starts_with("message yard-track: "),
        "{incomplete}"
    );
    assert!(incomplete.contains("$track"), "{incomplete}");
}

#[test]
fn matching_words_are_only_in_the_layouts_language() -> TestResult {
    let texts = TextLookup::new(&[ENGLISH, GERMAN, POLISH])?;
    let words = |tag: LanguageIdentifier| texts.matching_words(&tag, "shop-words");

    assert_eq!(words("en-US".parse()?)?, ["shop", "bad order"]);
    assert_eq!(words("de-AT".parse()?)?, ["werkstatt", "lackiererei"]);
    let missing = words("pl".parse()?).unwrap_err().to_string();
    assert_eq!(missing, "cannot find a message named shop-words");
    Ok(())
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
