//! Lists the reporting marks and names of real railroads. For example, "ATSF"
//! and "Santa Fe" are the same railroad. The list comes from
//! [Wikidata](https://www.wikidata.org/).

const FILE: &str = include_str!("../names.txt");

/// Returns one group of names for each railroad. The reporting marks come
/// first, as in `["PRR", "Pennsylvania Railroad", "Pennsy"]`.
pub fn groups() -> impl Iterator<Item = Vec<String>> {
    let railroads = FILE.lines().filter(|line| !line.starts_with('#'));
    railroads.map(|line| with_both_forms(line.split(" | ")))
}

// People write both "Baltimore & Ohio" and "Baltimore and Ohio". If a name can
// be spelled both ways, names.txt lists it once. This function adds the other
// spelling.
fn with_both_forms<'a>(names: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut all = Vec::new();

    for name in names {
        let with_and = name.replace(" & ", " and ");
        let with_ampersand = name.replace(" and ", " & ");

        for form in [name.to_owned(), with_and, with_ampersand] {
            if !all.contains(&form) {
                all.push(form);
            }
        }
    }

    all
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExample;
