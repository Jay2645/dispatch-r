//! These tests check which new passwords are refused. They also check that only
//! the right password matches a hash. The rules are in record 0011, section 2.

use std::error::Error;

use dispatchrr_server_shell::password::{PasswordChecker, PasswordError, PasswordHash};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

const GOOD_PASSWORD: &str = "caboose-lantern-42";

async fn hash(password: &str) -> TestResult<PasswordHash> {
    let checker = PasswordChecker::new()?;
    Ok(checker
        .hash_new_password(password.to_owned(), "Casey".to_owned())
        .await?)
}

async fn refusal(password: &str) -> Option<PasswordError> {
    let answer = hash(password).await.err()?;
    answer.downcast().ok().map(|error| *error)
}

#[tokio::test]
async fn only_the_right_password_matches() -> TestResult {
    let checker = PasswordChecker::new()?;
    let hash = hash(GOOD_PASSWORD).await?;

    for (password, expected) in [
        (GOOD_PASSWORD, true),
        ("caboose-lantern-43", false),
        ("Caboose-lantern-42", false),
        ("", false),
    ] {
        let is_right = checker.is_right_password(password.to_owned(), Some(hash.clone()));
        assert_eq!(is_right.await?, expected, "{password}");
    }

    Ok(())
}

#[tokio::test]
async fn no_password_is_right_for_an_unknown_name() -> TestResult {
    let checker = PasswordChecker::new()?;

    for password in [GOOD_PASSWORD, "a made-up password", ""] {
        assert!(!checker.is_right_password(password.to_owned(), None).await?);
    }

    Ok(())
}

#[tokio::test]
async fn a_new_password_has_8_to_128_characters() -> TestResult {
    let shortest = "q7#Vz!2k";
    let longest = "q7#Vz!2k".repeat(16);

    assert!(matches!(
        refusal("q7#Vz!2").await,
        Some(PasswordError::TooShort)
    ));
    hash(shortest).await?;
    hash(&longest).await?;
    let too_long = refusal(&format!("{longest}x")).await;
    assert!(matches!(too_long, Some(PasswordError::TooLong)));

    Ok(())
}

#[tokio::test]
async fn a_length_counts_letters_and_not_bytes() {
    // This password has 7 letters and 14 bytes.
    let refusal = refusal("жщюыэйъ").await;
    assert!(matches!(refusal, Some(PasswordError::TooShort)));
}

#[tokio::test]
async fn an_easy_password_is_refused() {
    // In these tests, the person signs in with the name Casey.
    for password in [
        "password1",
        "12345678",
        "qwertyuiop",
        "aaaaaaaaaaaa",
        "casey1234",
    ] {
        let refusal = refusal(password).await;
        assert!(
            matches!(refusal, Some(PasswordError::EasyToGuess)),
            "{password}"
        );
    }
}

#[tokio::test]
async fn a_password_made_from_the_name_is_refused() -> TestResult {
    let checker = PasswordChecker::new()?;

    for (name, password) in [
        ("Casey Quillfeather", "quillfeather"),
        ("Casey Quillfeather", "caseyquillfeather"),
        ("casey.quillfeather", "quillfeather"),
        ("Zo\u{eb}quill", "zoe\u{308}quill"),
        ("Zoe\u{308}quill", "zo\u{eb}quill"),
    ] {
        let answer = checker.hash_new_password(password.to_owned(), name.to_owned());
        let answer = answer.await;
        assert!(
            matches!(answer, Err(PasswordError::EasyToGuess)),
            "{password}"
        );
    }

    Ok(())
}

#[tokio::test]
async fn an_accented_letter_matches_in_both_of_its_forms() -> TestResult {
    let checker = PasswordChecker::new()?;
    let forms = ["ros\u{e9}-lantern-42", "rose\u{301}-lantern-42"];

    for (first, second) in [(forms[0], forms[1]), (forms[1], forms[0])] {
        let hash = hash(first).await?;
        let answer = checker.is_right_password(second.to_owned(), Some(hash));
        assert!(answer.await?, "{second}");
    }

    Ok(())
}

// OWASP's Password Storage Cheat Sheet gives these settings for Argon2id: 19
// MiB of memory, 2 passes, and 1 thread.
#[tokio::test]
async fn a_hash_uses_the_settings_that_owasp_recommends() -> TestResult {
    let text = String::from(hash(GOOD_PASSWORD).await?);
    assert!(
        text.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"),
        "{text}"
    );

    Ok(())
}

#[tokio::test]
async fn the_same_password_gets_a_different_hash_each_time() -> TestResult {
    assert_ne!(hash(GOOD_PASSWORD).await?, hash(GOOD_PASSWORD).await?);

    Ok(())
}

#[tokio::test]
async fn a_hash_with_a_missing_part_is_refused() -> TestResult {
    let whole = String::from(hash(GOOD_PASSWORD).await?);
    assert!(PasswordHash::try_from(whole.clone()).is_ok());

    let (without_hash, _) = whole.rsplit_once('$').ok_or("no hash")?;
    let (without_salt, _) = without_hash.rsplit_once('$').ok_or("no salt")?;

    for damaged in [without_hash, without_salt, ""] {
        let answer = PasswordHash::try_from(damaged.to_owned());
        assert!(answer.is_err(), "{damaged}");
    }

    Ok(())
}

#[tokio::test]
async fn a_hash_stays_out_of_the_log() -> TestResult {
    let hash = hash(GOOD_PASSWORD).await?;
    assert_eq!(format!("{hash:?}"), "PasswordHash(..)");

    Ok(())
}

#[test]
fn errors_say_what_is_wrong() {
    for (error, expected) in [
        (
            PasswordError::TooShort,
            "the password has fewer than 8 characters",
        ),
        (
            PasswordError::TooLong,
            "the password has more than 128 characters",
        ),
        (PasswordError::EasyToGuess, "the password is easy to guess"),
        (
            PasswordError::Busy,
            "too many passwords are being checked at once",
        ),
        (
            PasswordError::Failed("no memory".into()),
            "the password could not be checked: no memory",
        ),
    ] {
        assert_eq!(error.to_string(), expected);
    }
}
