//! These tests load made-up text files. The Polish plural forms are from the
//! [Unicode CLDR](https://cldr.unicode.org/) plural rules.

use std::error::Error;

use dispatchrr_core::{FluentArgs, LanguageIdentifier, MessageError, TextFile, TextLookup};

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
    text: "
shop-title = Werkstatt
",
};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

fn count_cars(language: &str, count: i32) -> TestResult<String> {
    let mut args = FluentArgs::new();
    args.set("count", count);
    let texts = TextLookup::new(&[ENGLISH, POLISH, GERMAN])?;
    Ok(texts.message(&language.parse()?, "shop-count", &args)?)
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
fn a_message_that_is_not_translated_is_in_english() -> TestResult {
    let texts = TextLookup::new(&[ENGLISH, GERMAN])?;
    let title = |tag: LanguageIdentifier| texts.message(&tag, "shop-title", &FluentArgs::new());

    assert_eq!(title("de".parse()?)?, "Werkstatt");
    assert_eq!(count_cars("de", 3)?, "cars");
    assert_eq!(title("de-AT".parse()?)?, "Werkstatt");
    assert_eq!(title("fr".parse()?)?, "Shop");
    Ok(())
}

#[test]
fn a_message_with_a_term_its_language_lacks_is_in_english() -> TestResult {
    // Fluent adds an invisible character before and after each value.
    let expected = "Mark \u{2068}ATSF 2650\u{2069} as a bad order";
    let texts = TextLookup::new(&[ENGLISH, POLISH])?;
    let mut args = FluentArgs::new();
    args.set("car", "ATSF 2650");

    let text = texts.message(&"pl".parse()?, "shop-mark", &args)?;
    assert_eq!(text, expected);
    Ok(())
}

#[test]
fn a_missing_message_and_an_empty_gap_are_errors() -> TestResult {
    let texts = TextLookup::new(&[ENGLISH])?;
    let english = "en-US".parse()?;
    let message = |key| texts.message(&english, key, &FluentArgs::new());

    assert_eq!(
        message("shop-door"),
        Err(MessageError::Missing("shop-door".to_owned()))
    );
    let error = message("shop-mark").unwrap_err().to_string();
    assert!(error.starts_with("message shop-mark: "), "{error}");
    assert!(error.contains("$car"), "{error}");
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

    let text = texts.message(&"en-US".parse()?, "yard-mark", &FluentArgs::new());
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

#[test]
fn chinese_uses_the_script_of_the_region() -> TestResult {
    let file = |language, text| TextFile {
        language,
        text,
        path: "shop.ftl",
    };
    let simplified = file("zh-Hans", "shop-title = 车间");
    let traditional = file("zh-Hant", "shop-title = 車間");
    let texts = TextLookup::new(&[simplified, traditional])?;
    let title = |tag: LanguageIdentifier| texts.message(&tag, "shop-title", &FluentArgs::new());

    assert_eq!(title("zh-TW".parse()?)?, "車間");
    assert_eq!(title("zh-HK".parse()?)?, "車間");
    assert_eq!(title("zh-CN".parse()?)?, "车间");
    Ok(())
}

#[test]
fn the_debug_text_lists_the_loaded_languages() -> TestResult {
    let texts = TextLookup::new(&[ENGLISH, GERMAN])?;
    assert_eq!(format!("{texts:?}"), r#"{"de", "en-US"}"#);
    Ok(())
}
