//! The expected IDs come from the tests of other [AT
//! Protocol](https://atproto.com/) programs. The syntax examples come from
//! atproto-interop-tests
//! (<https://github.com/bluesky-social/atproto-interop-tests>). The encoding
//! examples come from indigo (<https://github.com/bluesky-social/indigo>). We
//! made up a few more texts to test the limits.

use dispatchrr_core::{PermanentId, PermanentIdError, PermanentIdMaker};

/// The ID whose 64 bits are `bits`.
fn id_from_bits(bits: u64) -> Result<PermanentId, PermanentIdError> {
    let clock = (bits & 0x3FF) as u16;
    PermanentIdMaker::new(clock).make(bits >> 10)
}

#[test]
fn an_id_is_written_as_other_programs_write_it() -> Result<(), PermanentIdError> {
    let known = [
        (0, "2222222222222"),
        (1, "2222222222223"),
        (0x0102_0304_0506_0708, "242k52k4kg3sc"),
        (0x4000_0000_0000_0000, "6222222222222"),
    ];

    for (bits, text) in known {
        assert_eq!(id_from_bits(bits)?.to_string(), text);
        assert_eq!(text.parse(), id_from_bits(bits));
    }

    Ok(())
}

#[test]
fn well_formed_text_is_read_and_written_back_unchanged() {
    // The last text is the largest ID there is.
    for text in [
        "3jzfcijpj2z2a",
        "7777777777777",
        "3zzzzzzzzzzzz",
        "jzzzzzzzzzzzz",
    ] {
        let read: Result<PermanentId, _> = text.parse();
        assert_eq!(read.map(|id| id.to_string()), Ok(text.to_owned()));
    }
}

#[test]
fn text_that_is_not_an_id_is_refused() {
    let refused = [
        "",
        "222",
        "3jzfcijpj2z2",
        "3jzfcijpj2z2aa",
        "3jzfcijpj2z21",
        "0000000000000",
        "3JZFCIJPJ2Z2A",
        "3jzf-cij-pj2z-2a",
        "zzzzzzzzzzzzz",
        "kjzfcijpj2z2a",
        "3jzfcijpj2z\u{e9}",
    ];

    for text in refused {
        assert_eq!(
            text.parse::<PermanentId>(),
            Err(PermanentIdError::NotAnId),
            "{text}"
        );
    }
}

/// Puts each of the 128 ASCII characters in each place of an ID.
#[test]
fn only_the_characters_of_an_id_are_read_in_each_place() {
    for place in 0..13 {
        for byte in 0..128_u8 {
            let mut text = "3jzfcijpj2z2a".to_owned();
            text.replace_range(place..=place, &char::from(byte).to_string());

            let allowed = match byte {
                b'2'..=b'7' | b'a'..=b'j' => true,
                b'k'..=b'z' => place > 0,
                _ => false,
            };

            let read: Result<PermanentId, _> = text.parse();

            assert_eq!(read.is_ok(), allowed, "{text:?}");
            assert!(read.map_or(true, |id| id.to_string() == text), "{text:?}");
        }
    }
}

/// Puts a character that takes two bytes in each place where one fits. The text
/// is then as long as an ID, so the reader has to look at its characters.
#[test]
fn a_character_outside_ascii_is_refused_in_each_place() {
    for place in 0..12 {
        let mut text = "3jzfcijpj2z2a".to_owned();
        text.replace_range(place..=place + 1, "\u{e9}");

        assert_eq!(text.len(), 13);
        assert_eq!(
            text.parse::<PermanentId>(),
            Err(PermanentIdError::NotAnId),
            "{text}"
        );
    }
}

#[test]
fn text_of_the_wrong_length_is_not_an_id() {
    for length in (0..40).filter(|length| *length != 13) {
        let text = "3".repeat(length);
        assert_eq!(
            text.parse::<PermanentId>(),
            Err(PermanentIdError::NotAnId),
            "{length}"
        );
    }
}

#[test]
fn each_new_id_sorts_after_the_one_before() -> Result<(), PermanentIdError> {
    let mut maker = PermanentIdMaker::new(u16::MAX);
    // The clock stands still, then steps back.
    let ids = [
        maker.make(5_000)?,
        maker.make(5_000)?,
        maker.make(5_000)?,
        maker.make(10)?,
        maker.make(9_000)?,
    ];

    for pair in ids.windows(2) {
        assert!(pair[0] < pair[1]);
        assert!(pair[0].to_string() < pair[1].to_string());
    }

    assert_eq!(Ok(ids[4]), id_from_bits((9_000 << 10) | 0x3FF));
    Ok(())
}

#[test]
fn a_time_that_does_not_fit_is_refused() {
    let last = (1 << 53) - 1;
    let mut maker = PermanentIdMaker::new(0);

    assert!(maker.make(last).is_ok());
    assert_eq!(maker.make(0), Err(PermanentIdError::TimeOutOfRange));
    assert_eq!(
        PermanentIdMaker::new(0).make(1 << 53),
        Err(PermanentIdError::TimeOutOfRange)
    );
    assert_eq!(
        PermanentIdMaker::new(0).make(u64::MAX),
        Err(PermanentIdError::TimeOutOfRange)
    );
}

#[test]
fn errors_say_what_is_wrong() {
    assert_eq!(
        PermanentIdError::NotAnId.to_string(),
        "the text could not be read as a permanent ID"
    );
    assert_eq!(
        PermanentIdError::TimeOutOfRange.to_string(),
        "the time is later than a permanent ID can hold"
    );
}

#[test]
fn an_id_is_saved_as_its_text() -> Result<(), serde_json::Error> {
    let id: PermanentId = serde_json::from_str(r#""3jzfcijpj2z2a""#)?;

    assert_eq!(serde_json::to_string(&id)?, r#""3jzfcijpj2z2a""#);
    assert!(serde_json::from_str::<PermanentId>(r#""3JZFCIJPJ2Z2A""#).is_err());
    assert!(serde_json::from_str::<PermanentId>("7").is_err());
    Ok(())
}
