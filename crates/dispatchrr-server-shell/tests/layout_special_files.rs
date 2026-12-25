//! These tests try to read a device and a named pipe. The server shell must
//! refuse to open them.
#![cfg(unix)]

use std::os::unix::fs::symlink;
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use dispatchrr_server_shell::layout_access::{AccessError, LayoutAccess};

// The server shell refuses a pipe at once. If it opened the pipe, the test
// would wait this long and then fail.
const MOST_WAIT: Duration = Duration::from_secs(10);

// `/dev/null` is a device. If the server shell opened it, `read` would give an
// empty file.
#[test]
fn a_link_to_a_device_is_not_read() {
    let folder = tempfile::tempdir().unwrap();
    let link = folder.path().join("cars.txt");
    symlink("/dev/null", &link).unwrap();
    let access = LayoutAccess::new(folder.path().to_owned(), vec![]);

    let error = access.read(&link).unwrap_err();

    assert!(matches!(&error, AccessError::Unreadable(path, cause)
        if *path == link && cause.to_string() == "only ordinary files can be read"));
}

// If the server shell opened the pipe, `read` would wait until another program
// writes to the pipe. We call `read` in its own thread. If it gets stuck, the
// test can still fail after the time limit.
#[test]
fn a_named_pipe_is_not_read() {
    let folder = tempfile::tempdir().unwrap();
    let pipe = folder.path().join("cars.txt");
    let made = Command::new("mkfifo").arg(&pipe).status().unwrap();
    assert!(made.success());
    let access = LayoutAccess::new(folder.path().to_owned(), vec![]);
    let (sender, receiver) = mpsc::channel();
    let path = pipe.clone();
    thread::spawn(move || sender.send(access.read(&path)));

    let result = receiver
        .recv_timeout(MOST_WAIT)
        .expect("read must not wait for the pipe");

    let error = result.unwrap_err();
    assert!(matches!(&error, AccessError::Unreadable(path, cause)
        if *path == pipe && cause.to_string() == "only ordinary files can be read"));
}
