//! When a program on Windows looks for a file on another computer, Windows may
//! send the user name and a hash of the password to that computer. Attackers
//! use this to steal passwords. The attack is called [forced
//! authentication](https://attack.mitre.org/techniques/T1187/). This module
//! reads the text of a path to find out if the path leads to another computer.
//! Dispatch-R can then ask a person before it opens anything. The module gives
//! the same result for a path on Windows, Linux, and macOS.
//!
//! We read the path ourselves because the standard library finds a server name
//! only on Windows. The
//! [typed-path](https://github.com/chipsenkbeil/typed-path) crate works on
//! every system, but it misses the server in `\\.\UNC\server\share` and
//! `\??\UNC\server\share`.

use std::fmt;
use std::path::Path;

// Windows does not allow these characters in the name of a share. If part of a
// path is not valid Unicode, we read that part as `\u{fffd}`.
const NOT_IN_A_NAME: &[char] = &[
    '"', '*', '+', ',', '/', ':', ';', '<', '=', '>', '?', '[', ']', '|', '\u{fffd}',
];

/// A shared folder on another computer, as in `\\server\share`. Windows treats
/// capital and small letters alike in the server name and the share name.
/// `\\SERVER\Trains` and `\\server\trains` are the same share.
#[derive(Debug, Clone, Eq)]
pub struct NetworkShare {
    /// The name or address of the other computer.
    pub server: String,
    /// The name of the shared folder.
    pub share: String,
}

/// The place that a path leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathTarget {
    /// The path seems to be on this computer. If it goes through a mapped drive
    /// or a linked folder, it can still lead to another computer.
    Local,
    /// The path is in this shared folder.
    Network(NetworkShare),
    /// The path starts with two slashes or with `\??\`, but it does not clearly
    /// name a share, a drive letter, or a volume. The path may still lead to
    /// another computer.
    Unknown,
}

impl PathTarget {
    /// Reads the text of a path to find out where the path leads. This function
    /// never opens the path.
    pub fn of(path: &Path) -> Self {
        let written = path.to_string_lossy();
        // Windows accepts either slash.
        let path = written.replace('/', r"\");
        let mut device_prefixes = [r"\\?\", r"\\.\", r"\??\"].into_iter();

        let Some(device) = device_prefixes.find_map(|prefix| path.strip_prefix(prefix)) else {
            return path.strip_prefix(r"\\").map_or(Self::Local, share_target);
        };

        // If a path starts with one of these prefixes, Windows reads a forward
        // slash as part of a name.
        let is_exact = written.starts_with(r"\\?\") || written.starts_with(r"\??\");

        if is_exact && written.contains('/') {
            return Self::Unknown;
        }

        device_target(device)
    }
}

// In a device path, `..` can remove the drive letter or the share. Windows can
// also drop dots and spaces at the end of a name. If a name in the path is only
// dots and spaces, the answer is `Unknown`.
fn device_target(device: &str) -> PathTarget {
    let mut names = device.strip_suffix('\\').unwrap_or(device).split('\\');

    if names.any(|name| name.trim_matches(['.', ' ']).is_empty()) {
        return PathTarget::Unknown;
    }

    let (name, rest) = device.split_once('\\').unwrap_or((device, ""));

    match name.as_bytes() {
        [letter, b':'] if letter.is_ascii_alphabetic() => PathTarget::Local,
        name if name.eq_ignore_ascii_case(b"UNC") => share_target(rest),
        _ if is_volume(name) => PathTarget::Local,
        _ => PathTarget::Unknown,
    }
}

// Windows also gives every drive a long name in the form shown below.
fn is_volume(name: &str) -> bool {
    let example = "Volume{00000000-0000-0000-0000-000000000000}";
    let mut pairs = name.bytes().zip(example.bytes());
    name.len() == example.len()
        && pairs.all(|(byte, wanted)| byte == wanted || wanted == b'0' && byte.is_ascii_hexdigit())
}

// Reads the server and share from `server\share\file`. Windows ignores a `..`
// that would lead out of the share.
fn share_target(path: &str) -> PathTarget {
    let mut names = path.split('\\');

    let (Some(server), Some(share)) = (names.next(), names.next()) else {
        return PathTarget::Unknown;
    };

    if !is_clear_name(server) || !is_clear_name(share) {
        return PathTarget::Unknown;
    }

    PathTarget::Network(NetworkShare {
        server: server.to_owned(),
        share: share.to_owned(),
    })
}

fn is_clear_name(name: &str) -> bool {
    let is_allowed = |letter: char| !letter.is_control() && !NOT_IN_A_NAME.contains(&letter);
    !name.is_empty() && name.trim() == name && !name.ends_with('.') && name.chars().all(is_allowed)
}

impl PartialEq for NetworkShare {
    fn eq(&self, other: &Self) -> bool {
        self.server.eq_ignore_ascii_case(&other.server)
            && self.share.eq_ignore_ascii_case(&other.share)
    }
}

impl fmt::Display for NetworkShare {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, r"\\{}\{}", self.server, self.share)
    }
}
