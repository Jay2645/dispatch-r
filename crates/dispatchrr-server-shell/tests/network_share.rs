//! These tests look only at the text of each path. They pass on every system,
//! and the shares in them do not have to exist.

use std::path::Path;

use dispatchrr_server_shell::network_share::{NetworkShare, PathTarget};

fn share(server: &str, share: &str) -> NetworkShare {
    NetworkShare {
        server: server.to_owned(),
        share: share.to_owned(),
    }
}

#[test]
fn every_way_to_write_a_network_path_names_its_share() {
    let paths = [
        r"\\server\share",
        r"\\server\share\",
        r"\\server\share\Club.jmri\roster.xml",
        "//server/share",
        r"/\server/share\Club.jmri",
        r"\\SERVER\Share\Club.jmri",
        r"\\?\UNC\server\share",
        r"\\?\unc\server\share\Club.jmri",
        "//?/UNC/server/share/Club.jmri",
        r"\\.\UNC\server\share",
        r"\??\UNC\server\share",
        r"\\server\share\..\other",
        r"\\server\share\..\..\other\share",
        r"\\server\share\\Club.jmri",
        r"\\server\share\.. \...\Club.jmri",
        r"\\server\share\cars.xml:notes",
    ];

    for path in paths {
        let expected = PathTarget::Network(share("server", "share"));
        assert_eq!(PathTarget::of(Path::new(path)), expected, "{path}");
    }
}

// If `@SSL` comes after the server name, Windows connects to the server over
// the web.
#[test]
fn a_share_can_have_unusual_characters_in_its_names() {
    let names = [
        ("server@SSL@8443", "share"),
        ("192.0.2.20", "C$"),
        ("fe80--1.ipv6-literal.net", "Sam's trains (old) & more"),
        ("büro", "Züge"),
    ];

    for (server, name) in names {
        let path = format!(r"\\{server}\{name}\Club.jmri");
        let expected = PathTarget::Network(share(server, name));
        assert_eq!(PathTarget::of(Path::new(&path)), expected, "{path}");
    }
}

#[test]
fn a_drive_letter_or_an_ordinary_path_is_local() {
    let paths = [
        r"C:\Trains\Club.jmri",
        "C:/Trains/Club.jmri",
        r"z:\Club.jmri",
        r"\\?\C:\Trains\Club.jmri",
        r"\\.\C:",
        r"\\.\C:\",
        "//?/C:/Trains",
        r"C:\Trains\cars.xml:notes",
        r"C:\..\..\server\share",
        r"\\?\C:\Trains\.hidden\Club.",
        r"\\?\Volume{b75e2c83-0000-0000-0000-602f00000000}\",
        r"\\.\Volume{B75E2C83-0000-0000-0000-602F00000000}\Trains",
        "/mnt/nas/Club.jmri",
        "/home/someone/Club.jmri",
        r"C:\Trains\\server\share",
        "Club.jmri",
        r"\Trains",
        "",
    ];

    for path in paths {
        assert_eq!(PathTarget::of(Path::new(path)), PathTarget::Local, "{path}");
    }
}

// A path that starts with `\\?\GLOBALROOT` can lead to any device on Windows.
// Some of those devices are on other computers.
#[test]
fn a_path_that_only_looks_like_a_network_path_is_unknown() {
    let paths = [
        r"\\",
        r"\\server",
        r"\\server\",
        r"\\server\..\share",
        r"\\..\server\share",
        r"\\?\UNC\server",
        r"\\?\UNC",
        r"\\\?\UNC\server\share",
        r"\\?\GLOBALROOT\Device\Mup\server\share",
        r"\\.\pipe\name",
        r"\\?\CC:\Trains",
        r"\\?\1:\Trains",
        r"\\?\",
        r"\\?\Volumes\x",
        r"\\?\Volume{b75e2c83-0000-0000-0000-602f0000000g}\Trains",
        r"\\?\Volume{b75e2c83-0000-0000-0000-602f00000000}x\Trains",
        r"\\.\C:x",
    ];

    for path in paths {
        assert_eq!(
            PathTarget::of(Path::new(path)),
            PathTarget::Unknown,
            "{path}"
        );
    }
}

// In a device path, `..` can remove the drive letter or the share.
#[test]
fn a_device_path_that_can_climb_is_unknown() {
    let paths = [
        r"\\.\C:\..\UNC\evil\share\x",
        r"\\.\C:\Trains\..\..\UNC\evil\share\x",
        r"\\.\C:\?\..\..\UNC\evil\share\x",
        "//./C:/../UNC/evil/share/x",
        "//?/C:/../UNC/evil/share/x",
        r"\\?\C:\..\UNC\evil\share\x",
        r"\??\C:\..\UNC\evil\share\x",
        r"\\.\C:\..\GLOBALROOT\Device\Mup\evil\share\x",
        r"\\.\UNC\server\share\..\..\evil\share\x",
        "//?/UNC/server/share/../../evil/share/x",
        r"\\.\UNC\server\share\..\other",
        r"\\.\UNC\server\share\..",
        r"\\.\C:\.. \UNC\evil\share",
        r"\\.\C:\ ..\UNC\evil\share",
        r"\\.\C:\...\UNC\evil\share",
        r"\\.\C:\. .\UNC\evil\share",
        r"\\.\C:\Trains\.",
        r"\\?\Volume{x}\..\UNC\evil\share",
        r"\\?\Volume{b75e2c83-0000-0000-0000-602f00000000}\..\UNC\evil\share",
        r"\\.\C:\ ",
    ];

    for path in paths {
        assert_eq!(
            PathTarget::of(Path::new(path)),
            PathTarget::Unknown,
            "{path}"
        );
    }
}

#[test]
fn a_path_with_an_empty_name_near_the_start_is_unknown() {
    let paths = [
        r"\\\server\share",
        r"\\\server\share\..\..\evil\share",
        "////server/share",
        r"\\server\\share",
        r"\\.\UNC\\evil\share",
        r"\\.\\UNC\evil\share",
        r"\\.\C:\\Trains",
        r"\\.\C:\Trains\\",
    ];

    for path in paths {
        assert_eq!(
            PathTarget::of(Path::new(path)),
            PathTarget::Unknown,
            "{path}"
        );
    }
}

// After `\\?\` or `\??\`, a forward slash is part of a name.
#[test]
fn a_forward_slash_after_an_exact_prefix_is_unknown() {
    for prefix in [r"\\?\", r"\??\"] {
        for rest in [r"UNC\server/evil\share", r"UNC/server\share", "C:/Trains"] {
            let path = format!("{prefix}{rest}");
            let target = PathTarget::of(Path::new(&path));
            assert_eq!(target, PathTarget::Unknown, "{path}");
        }
    }
}

// A path can name the network driver that Windows should use. The driver's name
// starts with a semicolon and comes before the server name. One example is
// `;LanmanRedirector`.
#[test]
fn a_name_that_no_share_can_have_is_unknown() {
    let names = [
        ";LanmanRedirector",
        ";X:",
        "a;b",
        "C:",
        "a*",
        "a?",
        "a\"b",
        "a<b",
        "a>b",
        "a|b",
        "a+b",
        "a,b",
        "a=b",
        "[a",
        "a]",
        "a\tb",
        "a\u{fffd}",
        "a.",
        "a ",
        " a",
        "...",
        ".. ",
        " ",
    ];

    for name in names {
        for path in [
            format!(r"\\{name}\share\x"),
            format!(r"\\server\{name}\x"),
            format!(r"\\.\UNC\{name}\share"),
            format!(r"\\;LanmanRedirector\{name}\evil\share"),
        ] {
            let target = PathTarget::of(Path::new(&path));
            assert_eq!(target, PathTarget::Unknown, "{path}");
        }
    }
}

// If part of a name is not valid Unicode, we read that part as `\u{fffd}`. The
// names of different servers could then look the same.
#[cfg(unix)]
#[test]
fn a_share_name_that_is_not_text_is_unknown() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let path = OsStr::from_bytes(b"\\\\server\xff\\share");
    assert_eq!(PathTarget::of(Path::new(path)), PathTarget::Unknown);
}

#[test]
fn shares_are_the_same_only_if_both_names_are() {
    assert_eq!(share("server", "share"), share("Server", "SHARE"));
    assert_ne!(share("server", "share"), share("server", "other"));
    assert_ne!(share("server", "share"), share("server.example", "share"));
    assert_eq!(share("server", "share").to_string(), r"\\server\share");
}
