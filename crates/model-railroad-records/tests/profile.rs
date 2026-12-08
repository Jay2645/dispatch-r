//! Each test checks one rule from the section "The folder" in
//! `docs/reference/jmri-inventory-files.md`.

use model_railroad_records::{PathSetting, Prefix, ProfileError, ProfileFolders};

fn read(shared: &str, computer: Option<&str>) -> Result<ProfileFolders, ProfileError> {
    ProfileFolders::from_properties(shared.as_bytes(), computer.map(str::as_bytes))
}

fn setting(prefix: Option<Prefix>, path: &str) -> PathSetting {
    let path = path.to_owned();
    PathSetting { prefix, path }
}

fn profile_folder() -> PathSetting {
    setting(Some(Prefix::Profile), "")
}

#[test]
fn with_no_user_files_setting_the_user_files_folder_is_the_profile_folder() {
    assert_eq!(read("", None).unwrap().user_files, profile_folder());
    assert_eq!(read("", Some("")).unwrap().user_files, profile_folder());
}

#[test]
fn a_missing_shared_user_files_setting_counts_as_profile() {
    let computer = "jmri-implementation.user-files=home\\:Trains\n";
    let folders = read("", Some(computer)).unwrap();
    assert_eq!(folders.user_files, profile_folder());
}

#[test]
fn a_computer_user_files_setting_is_ignored_when_the_shared_one_starts_with_profile() {
    let shared = "jmri-implementation.user-files=profile\\:\n";
    let computer = "jmri-implementation.user-files=home\\:Trains\n";
    let folders = read(shared, Some(computer)).unwrap();
    assert_eq!(folders.user_files, profile_folder());
}

#[test]
fn a_computer_user_files_setting_is_used_when_the_shared_one_does_not_start_with_profile() {
    let shared = "jmri-implementation.user-files=home\\:Club\n";
    let computer = "jmri-implementation.user-files=settings\\:Trains\n";
    let folders = read(shared, Some(computer)).unwrap();
    assert_eq!(
        folders.user_files,
        setting(Some(Prefix::Settings), "Trains")
    );
}

#[test]
fn a_computer_without_its_own_file_uses_the_shared_user_files_setting() {
    let shared = "jmri-implementation.user-files=home\\:Club\n";
    let folders = read(shared, None).unwrap();
    assert_eq!(folders.user_files, setting(Some(Prefix::Home), "Club"));
}

#[test]
fn a_shared_roster_setting_wins_over_a_computer_one() {
    let shared = "jmri-jmrit-roster.directory=program\\:roster\n";
    let computer = "jmri-jmrit-roster.directory=home\\:Mine\n";
    let folders = read(shared, Some(computer)).unwrap();
    assert_eq!(
        folders.roster_folder,
        setting(Some(Prefix::Program), "roster")
    );
}

#[test]
fn a_roster_setting_in_a_computer_file_is_ignored() {
    let shared = "jmri-implementation.user-files=home\\:Club\n";
    let computer = "jmri-jmrit-roster.directory=home\\:Mine\n";
    let folders = read(shared, Some(computer)).unwrap();
    assert_eq!(folders.roster_folder, setting(Some(Prefix::Home), "Club"));
}

#[test]
fn an_unset_roster_folder_follows_a_computer_user_files_setting() {
    let shared = "jmri-implementation.user-files=home\\:Club\n";
    let computer = "jmri-implementation.user-files=home\\:Mine\n";
    let folders = read(shared, Some(computer)).unwrap();
    assert_eq!(folders.roster_folder, setting(Some(Prefix::Home), "Mine"));
}

#[test]
fn every_prefix_is_recognized() {
    let prefixes = [
        ("profile", Prefix::Profile),
        ("preference", Prefix::Preference),
        ("settings", Prefix::Settings),
        ("home", Prefix::Home),
        ("program", Prefix::Program),
    ];
    for (written, prefix) in prefixes {
        let shared = format!("jmri-jmrit-roster.directory={written}\\:Trains\n");
        let folders = read(&shared, None).unwrap();
        assert_eq!(folders.roster_folder, setting(Some(prefix), "Trains"));
    }
}

#[test]
fn an_escaped_plain_path_is_read_without_the_escapes() {
    let shared = "jmri-implementation.user-files=C\\:\\\\Trains\\\\Club\n";
    let folders = read(shared, None).unwrap();
    assert_eq!(folders.user_files, setting(None, "C:\\Trains\\Club"));
}

#[test]
fn a_broken_shared_file_is_reported_as_the_shared_one() {
    let error = read("key=\\u12", None).unwrap_err();
    assert!(matches!(error, ProfileError::Shared(_)));
}

#[test]
fn a_broken_computer_file_is_reported_as_the_computer_one() {
    let error = read("", Some("key=\\u12")).unwrap_err();
    assert!(matches!(error, ProfileError::Computer(_)));
}

#[test]
fn the_shared_error_message_names_the_shared_file() {
    let message = read("key=\\u12", None).unwrap_err().to_string();
    assert!(message.starts_with("profile/profile.properties is not a valid properties file"));
}

#[test]
fn the_computer_error_message_names_a_computer_file() {
    let message = read("", Some("key=\\u12")).unwrap_err().to_string();
    assert!(message.starts_with("a computer's own profile.properties"));
}
