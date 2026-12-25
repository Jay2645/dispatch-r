//! These tests check that a good settings file loads and that common mistakes
//! are reported.

use std::error::Error;

use dispatchrr_server_shell::entry_point::PlainHttp;
use dispatchrr_server_shell::install_settings::{InstallSettings, read_install_settings};

#[test]
fn every_setting_is_read() -> Result<(), Box<dyn Error>> {
    let settings = read_install_settings(
        r#"
        port = 8080
        own_addresses = ["trains.example", "localhost"]
        local_networks = ["2001:db8::/32"]
        layout_folder = 'D:\Trains\Pine Hollow'
        "#,
    )?;
    let expected = InstallSettings {
        port: 8080,
        plain_http: PlainHttp {
            own_addresses: vec!["trains.example".to_owned(), "localhost".to_owned()],
            local_networks: vec!["2001:db8::/32".parse()?],
        },
        layout_folder: r"D:\Trains\Pine Hollow".into(),
    };
    assert_eq!(settings, expected);

    Ok(())
}

#[test]
fn a_mistake_is_reported_with_its_line() {
    let mistakes = [
        ("own_addresses = []\nlayout_folder = 'pine-hollow'", "port"),
        ("port = 8080\nown_addresses = []", "layout_folder"),
        ("port = 8080\nown_adresses = []", "line 2"),
        (
            "port = 8080\nown_addresses = []\nlocal_networks = [\"home\"]",
            "line 3",
        ),
    ];

    for (text, expected) in mistakes {
        let message = read_install_settings(text).map_err(|error| error.to_string());
        assert!(
            message
                .as_ref()
                .is_err_and(|message| message.contains(expected)),
            "{message:?}"
        );
    }
}
