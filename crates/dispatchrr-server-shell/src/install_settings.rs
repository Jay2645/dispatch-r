//! This module reads the settings file of the web server. The file has the port
//! and the addresses that the server uses. The settings are in
//! [TOML](https://toml.io/) format. `docs/install.md` has an example.

use ipnet::IpNet;
use serde::Deserialize;

use crate::entry_point::PlainHttp;

/// The settings that the web server needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallSettings {
    /// The port that the server listens on.
    pub port: u16,
    /// The settings for reaching the server with plain http.
    pub plain_http: PlainHttp,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SettingsFile {
    port: u16,
    own_addresses: Vec<String>,
    #[serde(default)]
    local_networks: Vec<IpNet>,
}

/// Reads the text of a settings file.
///
/// # Errors
///
/// Returns an error with the line of the first mistake in the file.
// TODO: Accept web addresses with accented letters. A browser sends
// `zürich.example` as `xn--zrich-kva.example`, and the server refuses the
// request.
pub fn read_install_settings(text: &str) -> Result<InstallSettings, toml::de::Error> {
    let file: SettingsFile = toml::from_str(text)?;

    Ok(InstallSettings {
        port: file.port,
        plain_http: PlainHttp {
            own_addresses: file.own_addresses,
            local_networks: file.local_networks,
        },
    })
}
