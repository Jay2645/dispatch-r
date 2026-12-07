//! Where a layout folder keeps its user files and its roster, worked out from the contents of
//! its settings files. Nothing here touches the disk.
//!
//! Every rule comes from the "The folder" section of `docs/reference/jmri-inventory-files.md`.

use std::fmt::Write as _;
use std::path::PathBuf;

use layout_folder::{Error, FolderLocation, Locations, find_locations};

const USER_FILES: &str = "jmri-implementation.user-files";
const ROSTER: &str = "jmri-jmrit-roster.directory";

/// The settings file text with one `key=value` per line, the colon and backslash escaped as the file does.
fn settings(pairs: &[(&str, &str)]) -> String {
    let mut text = String::new();
    for (key, value) in pairs {
        let escaped = value.replace('\\', "\\\\").replace(':', "\\:");
        let _ = writeln!(text, "{key}={escaped}");
    }
    text
}

/// Finds the locations of a profile whose shared settings are `shared`.
fn shared_only(shared: &str) -> Result<Locations, Error> {
    find_locations(Some(shared.as_bytes()), None, false)
}

fn user_files(value: &str) -> Result<FolderLocation, Error> {
    shared_only(&settings(&[(USER_FILES, value)])).map(|found| found.user_files)
}

fn path(text: &str) -> PathBuf {
    PathBuf::from(text)
}

#[test]
fn with_nothing_set_the_user_files_and_the_roster_are_the_profile_folder() {
    let found = shared_only("#Shared\n").expect("found");
    assert_eq!(found.user_files, FolderLocation::Profile(path("")));
    assert_eq!(found.roster, FolderLocation::Profile(path("")));
}

#[test]
fn the_file_names_are_the_ones_the_description_gives() {
    assert_eq!(layout_folder::OPERATIONS_FOLDER, "operations");
    assert_eq!(layout_folder::SETTINGS_FILE, "Operations.xml");
    assert_eq!(
        layout_folder::LOCATIONS_FILE,
        "OperationsLocationRoster.xml"
    );
    assert_eq!(layout_folder::CARS_FILE, "OperationsCarRoster.xml");
    assert_eq!(layout_folder::ENGINES_FILE, "OperationsEngineRoster.xml");
    assert_eq!(layout_folder::ROSTER_INDEX_FILE, "roster.xml");
    assert_eq!(layout_folder::ROSTER_FILES_FOLDER, "roster");
}

#[test]
fn a_profile_prefix_with_a_path_is_inside_the_profile_folder() {
    let found = shared_only(&format!("{USER_FILES}=profile\\:layout-data\n")).expect("found");
    assert_eq!(
        found.user_files,
        FolderLocation::Profile(path("layout-data"))
    );
    assert_eq!(found.roster, FolderLocation::Profile(path("layout-data")));
}

#[test]
fn the_escaped_colon_of_a_properties_file_is_read() {
    for text in [
        format!("{USER_FILES}=profile\\:sub/dir\n"),
        format!("{USER_FILES} = profile:sub/dir\n"),
    ] {
        let found = shared_only(&text).expect("found");
        assert_eq!(found.user_files, FolderLocation::Profile(path("sub/dir")));
    }
}

#[test]
fn a_bare_profile_prefix_is_the_profile_folder() {
    assert_eq!(
        user_files("profile:").expect("found"),
        FolderLocation::Profile(path(""))
    );
}

#[test]
fn every_prefix_and_a_full_path_is_returned_as_what_it_is() {
    let cases = [
        ("profile:data", FolderLocation::Profile(path("data"))),
        (
            "settings:layouts",
            FolderLocation::Settings(path("layouts")),
        ),
        ("home:JMRI/files", FolderLocation::Home(path("JMRI/files"))),
        (
            "program:resources",
            FolderLocation::Program(path("resources")),
        ),
        (
            "/srv/jmri/files",
            FolderLocation::Absolute("/srv/jmri/files".to_string()),
        ),
    ];
    for (value, expected) in cases {
        assert_eq!(user_files(value).expect(value), expected, "{value}");
    }
}

#[test]
fn a_prefix_followed_by_a_full_path_is_that_full_path() {
    let cases = [
        ("profile:/srv/x", "/srv/x"),
        ("profile:C:\\x", "C:\\x"),
        ("home:/srv/x", "/srv/x"),
        ("settings:\\\\server\\x", "\\\\server\\x"),
        ("program:c:/x", "c:/x"),
    ];
    for (value, rest) in cases {
        assert_eq!(
            user_files(value).expect(value),
            FolderLocation::Absolute(rest.to_string()),
            "{value}"
        );
    }
    let roster = shared_only(&settings(&[(ROSTER, "preference:\\\\server\\x")])).expect("found");
    assert_eq!(
        roster.roster,
        FolderLocation::Absolute("\\\\server\\x".to_string())
    );
}

#[test]
fn a_profile_or_preference_path_is_never_rooted() {
    let cases = [
        ("profile:/a", FolderLocation::Absolute("/a".to_string())),
        ("profile:\\a", FolderLocation::Absolute("\\a".to_string())),
        (
            "profile:C:\\a",
            FolderLocation::Absolute("C:\\a".to_string()),
        ),
        ("profile:c:a", FolderLocation::Absolute("c:a".to_string())),
        ("profile:a/b", FolderLocation::Profile(path("a/b"))),
        ("profile:./a", FolderLocation::Profile(path("./a"))),
        ("profile:", FolderLocation::Profile(path(""))),
    ];
    for (value, expected) in cases {
        let found = user_files(value).expect(value);
        assert_eq!(found, expected, "{value}");
        if let FolderLocation::Profile(inside) | FolderLocation::Preference(inside) = found {
            let text = inside.to_string_lossy().into_owned();
            let drive = text.as_bytes().get(1) == Some(&b':');
            assert!(
                !text.starts_with(['/', '\\']) && !drive,
                "{value} gave {text:?}"
            );
        }
    }
}

#[test]
fn an_empty_roster_value_reads_as_the_preference_prefix() {
    let found =
        shared_only(&settings(&[(USER_FILES, "profile:data"), (ROSTER, "")])).expect("found");
    assert_eq!(found.roster, FolderLocation::Preference(path("")));
}

#[test]
fn the_not_a_profile_message_names_both_forms() {
    let message = Error::NotAProfile.to_string();
    assert!(message.contains("profile/profile.properties"), "{message}");
    assert!(message.contains("older"), "{message}");
}

#[test]
fn a_preference_prefix_is_inside_the_user_files_location_for_the_roster() {
    let text = settings(&[(USER_FILES, "profile:data"), (ROSTER, "preference:rosters")]);
    let found = shared_only(&text).expect("found");
    assert_eq!(found.user_files, FolderLocation::Profile(path("data")));
    assert_eq!(found.roster, FolderLocation::Preference(path("rosters")));
}

#[test]
fn a_windows_style_full_path_is_absolute() {
    for value in [
        "C:\\JMRI\\files",
        "c:/JMRI/files",
        "\\\\server\\share\\jmri",
    ] {
        assert_eq!(
            user_files(value).expect(value),
            FolderLocation::Absolute(value.to_string()),
            "{value}"
        );
    }
}

#[test]
fn a_roster_setting_is_returned_whatever_it_points_at() {
    let cases = [
        ("profile:rosters", FolderLocation::Profile(path("rosters"))),
        ("home:rosters", FolderLocation::Home(path("rosters"))),
        (
            "settings:rosters",
            FolderLocation::Settings(path("rosters")),
        ),
        ("program:rosters", FolderLocation::Program(path("rosters"))),
        (
            "/srv/rosters",
            FolderLocation::Absolute("/srv/rosters".to_string()),
        ),
    ];
    for (value, expected) in cases {
        let found = shared_only(&settings(&[(ROSTER, value)])).expect(value);
        assert_eq!(found.roster, expected, "{value}");
        assert_eq!(found.user_files, FolderLocation::Profile(path("")));
    }
}

#[test]
fn a_profile_or_preference_path_that_climbs_out_is_an_error_naming_the_value() {
    for value in [
        "profile:../elsewhere",
        "profile:a/../../elsewhere",
        "profile:..\\elsewhere",
    ] {
        let result = user_files(value);
        assert!(
            matches!(&result, Err(Error::LocationOutsideFolder { key, value: v })
                if key == USER_FILES && v == value),
            "{value} gave {result:?}"
        );
        let message = result.expect_err("refused").to_string();
        assert!(message.contains(value), "{message}");
    }
    let text = settings(&[(ROSTER, "preference:../elsewhere")]);
    let result = shared_only(&text);
    assert!(
        matches!(&result, Err(Error::LocationOutsideFolder { key, value })
            if key == ROSTER && value == "preference:../elsewhere"),
        "{result:?}"
    );
}

#[test]
fn a_form_the_description_does_not_give_is_an_error_naming_the_value() {
    // A bare relative path, an empty value, and the user-files location pointing at itself.
    for value in ["layout-data", "", "preference:", "preference:x"] {
        let result = user_files(value);
        assert!(
            matches!(&result, Err(Error::LocationNotUnderstood { key, .. }) if key == USER_FILES),
            "{value:?} gave {result:?}"
        );
    }
}

#[test]
fn a_shared_value_that_starts_with_profile_wins_over_a_computers_own() {
    let shared = settings(&[(USER_FILES, "profile:shared")]);
    let own = settings(&[(USER_FILES, "profile:mine")]);
    let found =
        find_locations(Some(shared.as_bytes()), Some(own.as_bytes()), false).expect("found");
    assert_eq!(found.user_files, FolderLocation::Profile(path("shared")));
}

#[test]
fn a_computers_own_value_is_used_when_the_shared_one_does_not_start_with_profile() {
    let shared = settings(&[(USER_FILES, "home:JMRI/files")]);
    let own = settings(&[(USER_FILES, "profile:mine")]);
    let found =
        find_locations(Some(shared.as_bytes()), Some(own.as_bytes()), false).expect("found");
    assert_eq!(found.user_files, FolderLocation::Profile(path("mine")));
}

#[test]
fn without_a_computers_value_the_shared_one_is_used() {
    let shared = settings(&[(USER_FILES, "home:JMRI/files")]);
    let no_key = "#nothing here\n";
    let cases = [None, Some(no_key), Some("")];
    for own in cases {
        let found =
            find_locations(Some(shared.as_bytes()), own.map(str::as_bytes), false).expect("found");
        assert_eq!(
            found.user_files,
            FolderLocation::Home(path("JMRI/files")),
            "{own:?}"
        );
    }
}

#[test]
fn the_roster_setting_of_a_computer_is_not_read() {
    let shared = settings(&[(USER_FILES, "home:x")]);
    let own = settings(&[(USER_FILES, "profile:mine"), (ROSTER, "profile:other")]);
    let found =
        find_locations(Some(shared.as_bytes()), Some(own.as_bytes()), false).expect("found");
    assert_eq!(found.roster, FolderLocation::Profile(path("mine")));
}

#[test]
fn an_older_profile_has_no_location_settings_so_the_defaults_apply() {
    // An older profile has no `profile/` folder, so there are no shared settings to give.
    let found = find_locations(None, None, true).expect("found");
    assert_eq!(found.user_files, FolderLocation::Profile(path("")));
    assert_eq!(found.roster, FolderLocation::Profile(path("")));
}

#[test]
fn the_older_profile_flag_never_hides_shared_settings_that_are_given() {
    let shared = settings(&[(USER_FILES, "home:x")]);
    let found = find_locations(Some(shared.as_bytes()), None, true).expect("found");
    assert_eq!(found.user_files, FolderLocation::Home(path("x")));
}

#[test]
fn no_settings_and_no_older_profile_is_not_a_profile() {
    let result = find_locations(None, None, false);
    assert_eq!(result, Err(Error::NotAProfile));
}

#[test]
fn settings_that_cannot_be_read_are_an_error_naming_the_file() {
    let result = find_locations(Some(b"key=\\u12\n"), None, false);
    assert!(
        matches!(&result, Err(Error::BadProperties { file, .. })
            if file == "profile/profile.properties"),
        "{result:?}"
    );
    let result = find_locations(Some(b"#ok\n"), Some(b"key=\\u12\n"), false);
    assert!(
        matches!(&result, Err(Error::BadProperties { file, .. })
            if file.contains("<computer>")),
        "{result:?}"
    );
}
