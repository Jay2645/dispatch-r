//! Lists the reporting marks and names of real railroads. For example, "ATSF"
//! and "Santa Fe" are the same railroad. The list comes from
//! [Wikidata](https://www.wikidata.org/).

const FILE: &str = include_str!("../names.txt");

/// Returns one group of names for each railroad. The reporting marks come
/// first, as in `["PRR", "Pennsylvania Railroad", "Pennsy"]`.
pub fn groups() -> impl Iterator<Item = Vec<String>> {
    lines().map(|line| with_both_forms(line.split(" | ")))
}

/// Returns the reporting marks of each railroad, such as `["CP", "CPAA"]`. A
/// mark that has a small letter is not included.
pub fn reporting_marks() -> impl Iterator<Item = Vec<&'static str>> {
    // Each line of names.txt starts with the reporting marks of one railroad.
    // The marks stop before the first name that has a space or a small letter.
    lines().map(|line| {
        line.split(" | ")
            .take_while(|name| !name.contains(' ') && !name.chars().any(char::is_lowercase))
            .collect()
    })
}

/// Returns the name as it is written, the name with "and" for each "&", and the
/// name with "&" for each "and". People write a name in each of these ways.
pub fn spellings(name: &str) -> [String; 3] {
    let with_and = name.replace(" & ", " and ").replace('&', " and ");
    let with_ampersand = name.replace(" and ", " & ");
    [name.to_owned(), with_and, with_ampersand]
}

fn lines() -> impl Iterator<Item = &'static str> {
    FILE.lines().filter(|line| !line.starts_with('#'))
}

// If a name has more than one spelling, names.txt lists one of them. This
// function adds the others.
fn with_both_forms<'a>(names: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut all = Vec::new();

    for form in names.flat_map(spellings) {
        if !all.contains(&form) {
            all.push(form);
        }
    }

    all
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExample;
