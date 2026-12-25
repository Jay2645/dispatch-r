//! Splits a text into lowercase words. The
//! [deunicode](https://crates.io/crates/deunicode) crate turns the letters of
//! other alphabets into the letters a to z.

use deunicode::deunicode_char;

// Splits the text at each space, and then splits each piece into words. For
// example, `Shop SD40-2` gives `[[shop], [sd, 40, 2]]`.
pub(crate) fn pieces(text: &str) -> Vec<Vec<String>> {
    let mut plain = String::new();

    // Russians often write е instead of ё, so we treat them as the same letter.
    for character in text.to_lowercase().replace('ё', "е").chars() {
        push_plain(&mut plain, character);
    }

    let pieces = glue_spaced_ampersands(&plain)
        .into_iter()
        .map(|piece| piece_words(&piece));
    pieces.filter(|words| !words.is_empty()).collect()
}

/// Splits a text into the words that a search compares. For example, "Shop
/// SD40-2" has the words `shop`, `sd`, `40`, and `2`.
pub fn words(text: &str) -> Vec<String> {
    pieces(text).concat()
}

// We keep Chinese characters, because deunicode turns two different characters
// with the same sound into the same letters. Japanese uses 々 to repeat the
// character before it.
pub(crate) fn is_chinese(character: char) -> bool {
    matches!(character,
        '々' | '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}'
        | '\u{F900}'..='\u{FAFF}' | '\u{20000}'..='\u{323AF}')
}

// Adds a letter as lowercase letters from a to z. Adds a symbol as plain
// punctuation, such as `'` for a curly apostrophe.
fn push_plain(plain: &mut String, character: char) {
    if character.is_ascii() || is_chinese(character) {
        plain.push(character);
        return;
    }

    let Some(ascii) = deunicode_char(character) else {
        plain.push(character);
        return;
    };

    if character.is_numeric() && ascii.contains('/') {
        // A fraction such as ½ becomes `/1/2/`, so `1½` does not become 112.
        plain.extend(["/", ascii, "/"]);
        return;
    }

    if character.is_alphanumeric() {
        let letters = ascii.chars().filter(char::is_ascii_alphanumeric);
        plain.extend(letters.map(|letter| letter.to_ascii_lowercase()));
        return;
    }

    plain.push_str(&ascii.replace(|symbol: char| !symbol.is_ascii_punctuation(), " "));
}

// Splits the text at each space, but keeps initials such as `A. T. & S. F.`
// together. `Chicago & N. W.` is split into `chicago` and `n.w.`, because
// `chicago` is a whole word.
fn glue_spaced_ampersands(plain: &str) -> Vec<String> {
    let spaced = plain.replace(" &", " & ").replace("& ", " & ");
    let mut rest: Vec<String> = spaced.split_whitespace().rev().map(str::to_owned).collect();
    let mut pieces = Vec::new();

    while let Some(piece) = rest.pop() {
        if piece != "&" {
            pieces.push(piece);
            continue;
        }

        let left = take_initials(&mut pieces);
        let mut right = take_initials(&mut rest);
        right.reverse();

        if joins(&left, &right) {
            pieces.push(format!("{}&{}", left.concat(), right.concat()));
        } else {
            pieces.extend([left.concat(), right.concat()]);
        }
    }

    pieces
}

// If `words` ends in initials, takes them all. If not, takes the last word.
fn take_initials(words: &mut Vec<String>) -> Vec<String> {
    let run = words
        .iter()
        .rev()
        .take_while(|word| initials(word).is_some());
    let count = run.count().max(1);
    words.split_off(words.len().saturating_sub(count))
}

// Returns true if the `&` joins both sides into one word, as in `A. T. & S. F.`
// and `C & NW`. The sides of `Chicago & N. W.` stay apart.
fn joins(left: &[String], right: &[String]) -> bool {
    let all_initials = |side: &[String]| side.iter().all(|piece| initials(piece).is_some());
    let lone_initial = |side: &[String]| matches!(side, [one] if initials(one) == Some(1));
    (all_initials(left) && all_initials(right)) || lone_initial(left) || lone_initial(right)
}

// Counts the letters in initials such as `n`, `n.`, or `n.w.`. Returns `None`
// for any other text, such as `nw` or `chicago`.
fn initials(piece: &str) -> Option<usize> {
    let dots = piece.matches('.').count();
    let letters = piece.chars().count() - dots;
    let plain = piece
        .chars()
        .all(|character| character == '.' || character.is_alphabetic());
    (plain && (letters == 1 || letters == dots)).then_some(letters)
}

// Splits `sd40-2` into `sd`, `40`, and `2`.
fn piece_words(piece: &str) -> Vec<String> {
    let mut previous = ' ';
    let separated: Vec<char> = piece
        .chars()
        .filter_map(|character| {
            let kept = joiner_or_space(character, previous);
            previous = character;
            kept
        })
        .collect();
    let runs = separated.chunk_by(|first, second| {
        first.is_numeric() == second.is_numeric() && first.is_whitespace() == second.is_whitespace()
    });
    let words = runs.map(|run| run.iter().collect::<String>());
    words.filter(|word| !word.starts_with(' ')).collect()
}

// Turns `C&NW` into one word. A symbol after a digit becomes a space, because
// `3&4` must not turn into the number 34.
fn joiner_or_space(character: char, previous: char) -> Option<char> {
    match character {
        '.' | '\'' | '&' if previous.is_numeric() => Some(' '),
        '.' | '\'' | '&' => None,
        _ if character.is_alphanumeric() => Some(character),
        _ => Some(' '),
    }
}
