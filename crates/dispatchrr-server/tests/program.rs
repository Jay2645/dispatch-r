//! Runs the real server program and sends requests to it over the network. Each
//! test puts the layout's folder in the data folder.

mod common;

use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use common::copy_layout;
use dispatchrr_equipment::ItemKeys;
use dispatchrr_inventory::{ItemList, LayoutPart, UnreadablePart};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::net::TcpStream;
use tokio::process::{Child, ChildStdout, Command};
use tokio::time::timeout;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

// A test waits at most this long for the server.
const LONGEST_WAIT: Duration = Duration::from_secs(15);
// The server reads the layout again after this time.
const TIME_BETWEEN_READS: Duration = Duration::from_secs(10);

const ITEMS: &str = "/api/v0/equipment/items";

struct Server {
    program: Child,
    log: Lines<BufReader<ChildStdout>>,
}

// If a test picked the port, another test could take it before the server
// starts. With port 0, the server gets a free port.
fn write_install_settings(data_folder: &Path) -> TestResult {
    let layout_folder = data_folder.join("layout");
    let settings = format!(
        "port = 0\nown_addresses = ['trains.example']\nlayout_folder = '{}'",
        layout_folder.display()
    );
    fs::write(data_folder.join("install.toml"), settings)?;
    Ok(())
}

fn start(data_folder: &Path) -> TestResult<Server> {
    let mut program = Command::new(env!("CARGO_BIN_EXE_dispatchrr-server"))
        .arg(data_folder)
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()?;
    let output = program.stdout.take().ok_or("the server has no output")?;
    let log = BufReader::new(output).lines();
    Ok(Server { program, log })
}

impl Server {
    #[expect(
        clippy::print_stdout,
        reason = "if a test fails, Cargo shows what the server printed"
    )]
    async fn next_line(&mut self, longest_wait: Duration) -> TestResult<String> {
        let line = timeout(longest_wait, self.log.next_line()).await??;
        let line = line.ok_or("the server stopped")?;
        println!("{line}");
        Ok(line)
    }

    // The server prints its address before it reads the layout.
    async fn port(&mut self) -> TestResult<u16> {
        let prefix = "http://trains.example:";
        let line = self.wait_for(prefix).await?;
        let (_, end) = line.split_once(prefix).ok_or("the address is missing")?;
        let (port, _) = end.split_once(' ').ok_or("the port is missing")?;
        Ok(port.parse()?)
    }

    async fn wait_for(&mut self, words: &str) -> TestResult<String> {
        self.wait_at_most(LONGEST_WAIT, words).await
    }

    async fn wait_at_most(&mut self, longest_wait: Duration, words: &str) -> TestResult<String> {
        loop {
            let line = self.next_line(longest_wait).await;
            let line = line.map_err(|problem| format!("waited for {words:?}: {problem}"))?;

            if line.contains(words) {
                return Ok(line);
            }
        }
    }
}

async fn answer_to(port: u16, path: &str, host: &str) -> TestResult<String> {
    let mut browser = TcpStream::connect(("127.0.0.1", port)).await?;
    let request = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
    browser.write_all(request.as_bytes()).await?;
    let mut answer = String::new();
    timeout(LONGEST_WAIT, browser.read_to_string(&mut answer)).await??;
    Ok(answer)
}

async fn item_list(port: u16) -> TestResult<ItemList> {
    let answer = answer_to(port, ITEMS, "trains.example").await?;
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    let (_, json) = answer.split_once("\r\n\r\n").ok_or("the list is missing")?;
    Ok(serde_json::from_str(json)?)
}

// TODO: Build the web page in the automatic checks, then test the words on the
// page. If the page is missing, the server answers 404.
async fn check_first_page(port: u16) -> TestResult {
    let answer = answer_to(port, "/", "trains.example").await?;
    let page_or_none = ["HTTP/1.1 200", "HTTP/1.1 404"];
    assert!(
        page_or_none.iter().any(|status| answer.starts_with(status)),
        "{answer}"
    );

    Ok(())
}

// If the server could not read a file twice in a row, it names the file. Here
// it has read the file only once.
fn unnamed(part: LayoutPart) -> UnreadablePart {
    UnreadablePart {
        part,
        file: None,
        has_older_copy: false,
    }
}

#[tokio::test]
async fn the_server_answers_at_its_own_address_only() -> TestResult {
    let folder = tempfile::tempdir()?;
    write_install_settings(folder.path())?;
    let mut server = start(folder.path())?;
    let port = server.port().await?;
    check_first_page(port).await?;

    for path in ["/", ITEMS] {
        let refusal = answer_to(port, path, "attacker.example").await?;
        assert!(refusal.starts_with("HTTP/1.1 403"), "{refusal}");
    }

    Ok(())
}

#[tokio::test]
async fn the_server_stops_if_a_settings_file_has_a_mistake() -> TestResult {
    let cases = [
        (
            "install.toml",
            "port = 8080\nown_adresses = []",
            "install.toml has a mistake in it: TOML parse error at line 2",
        ),
        (
            "layout.toml",
            "label_codes = 'none'\ncopy_number = 'plain'",
            "layout.toml has a mistake in it: line 2: unknown field `copy_number`",
        ),
    ];

    for (file, text, problem) in cases {
        let folder = tempfile::tempdir()?;
        write_install_settings(folder.path())?;
        fs::write(folder.path().join(file), text)?;
        let mut server = start(folder.path())?;
        server.wait_for(problem).await?;
        let status = timeout(LONGEST_WAIT, server.program.wait()).await??;
        assert!(!status.success());
    }

    Ok(())
}

#[tokio::test]
async fn the_server_warns_if_it_cannot_tell_where_its_data_folder_is() -> TestResult {
    let missing = tempfile::tempdir()?.path().join("missing");
    let mut server = start(&missing)?;
    let warning = format!("cannot tell if {} is on this computer", missing.display());
    server.wait_for(&warning).await?;
    Ok(())
}

// Windows shares each drive under a name such as `C$`. Only an administrator
// can open that share.
#[cfg(windows)]
#[tokio::test]
#[ignore = "to run this test, open the terminal as an administrator"]
async fn the_server_starts_and_warns_if_its_data_is_on_a_network_share() -> TestResult {
    let folder = tempfile::tempdir()?;
    write_install_settings(folder.path())?;
    let path = folder.path().to_str().ok_or("the path is not text")?;
    let share = format!(r"\\localhost\{}", path.replacen(':', "$", 1));

    let mut server = start(Path::new(&share))?;
    server.wait_for("that folder is on a network share").await?;
    server.port().await?;
    Ok(())
}

// See ARCH-8 in `docs/REQUIREMENTS.md` for the size of the largest layout.
#[tokio::test]
async fn the_server_logs_and_sends_the_records_of_the_largest_layout() -> TestResult {
    let folder = tempfile::tempdir()?;
    write_install_settings(folder.path())?;
    copy_layout("mega.jmri", &folder.path().join("layout"))?;
    let mut server = start(folder.path())?;
    let port = server.port().await?;
    server.wait_for("read 13000 cars").await?;
    server.wait_for("read 5000 locomotives").await?;
    server.wait_for("read 5000 DCC records").await?;

    let list = item_list(port).await?;
    let items = list.items.ok_or("the server has no list")?;
    let (cars, locomotives): (Vec<_>, Vec<_>) = items
        .iter()
        .partition(|item| matches!(item.keys, ItemKeys::Car(_)));
    assert_eq!([cars.len(), locomotives.len()], [13_000, 5_000]);
    assert_eq!(list.unreadable, []);

    Ok(())
}

#[tokio::test]
async fn the_log_names_each_file_that_cannot_be_read() -> TestResult {
    let folder = tempfile::tempdir()?;
    write_install_settings(folder.path())?;
    let layout = folder.path().join("layout");
    copy_layout("sample.jmri", &layout)?;

    for file in common::FILES {
        fs::write(layout.join("drive").join(file), "")?;
    }

    let mut server = start(folder.path())?;
    let mut names = vec![
        "OperationsCarRoster.xml",
        "OperationsEngineRoster.xml",
        "OperationsLocationRoster.xml",
        "roster.xml",
    ];

    while !names.is_empty() {
        let line = server.next_line(LONGEST_WAIT).await?;
        names.retain(|name| !line.contains(name));
    }

    Ok(())
}

// In this test, [JMRI](https://www.jmri.org/) is set up to use a folder on
// another computer.
#[tokio::test]
async fn the_log_names_a_folder_on_a_share_that_nobody_approved() -> TestResult {
    let folder = tempfile::tempdir()?;
    write_install_settings(folder.path())?;
    let layout = folder.path().join("layout");
    copy_layout("sample.jmri", &layout)?;
    let settings = "jmri-implementation.user-files=//server.invalid/share/trains";
    fs::write(layout.join(common::SETTINGS), settings)?;
    let mut server = start(folder.path())?;
    server
        .wait_for(r"//server.invalid/share/trains: the network folder \\server.invalid\share")
        .await?;
    Ok(())
}

#[tokio::test]
async fn the_server_checks_the_layouts_settings_and_uses_them() -> TestResult {
    let folder = tempfile::tempdir()?;
    write_install_settings(folder.path())?;
    copy_layout("sample.jmri", &folder.path().join("layout"))?;
    let settings = "label_codes = { after_road_number = 4 }\ncopy_numbers = 'plain'\n[places.9s9]";
    fs::write(folder.path().join("layout.toml"), settings)?;
    let mut server = start(folder.path())?;
    let port = server.port().await?;
    server
        .wait_for("check layout.toml: the layout has no place with the ID 9s9")
        .await?;
    server.wait_for("read 6 cars").await?;

    // In these settings, each road number ends with a label code. The road
    // numbers in the sample layout have no label codes.
    let items = item_list(port).await?.items;
    let items = items.ok_or("the server has no list")?;
    // One locomotive has both an equipment record and a DCC record. The list
    // has that locomotive only once.
    assert_eq!(items.len(), 6 + 7);
    assert!(items.iter().all(|item| item.needs_label_code));

    Ok(())
}

#[tokio::test]
async fn the_server_answers_if_the_layouts_folder_is_missing() -> TestResult {
    let folder = tempfile::tempdir()?;
    write_install_settings(folder.path())?;
    let mut server = start(folder.path())?;
    let port = server.port().await?;
    server.wait_for("layout is missing").await?;
    check_first_page(port).await?;

    let list = item_list(port).await?;
    assert_eq!(list.items, None);
    assert_eq!(list.unreadable, [unnamed(LayoutPart::Folder)]);

    Ok(())
}

#[tokio::test]
async fn the_list_names_the_part_that_cannot_be_read() -> TestResult {
    let folder = tempfile::tempdir()?;
    write_install_settings(folder.path())?;
    let layout = folder.path().join("layout");
    copy_layout("sample.jmri", &layout)?;
    fs::write(layout.join("drive").join(common::FILES[3]), "")?;
    let mut server = start(folder.path())?;
    let port = server.port().await?;
    server.wait_for("read 6 cars").await?;

    let list = item_list(port).await?;
    assert_eq!(list.unreadable, [unnamed(LayoutPart::DccRecords)]);

    Ok(())
}

#[tokio::test]
async fn the_server_finds_a_layout_that_appears_later() -> TestResult {
    let folder = tempfile::tempdir()?;
    write_install_settings(folder.path())?;
    let unplugged = folder.path().join("unplugged");
    copy_layout("sample.jmri", &unplugged)?;
    let mut server = start(folder.path())?;
    server.wait_for("layout is missing").await?;

    let layout = folder.path().join("layout");
    fs::rename(unplugged, &layout)?;
    let solved = format!("solved: {} is missing", layout.display());
    server
        .wait_at_most(TIME_BETWEEN_READS + LONGEST_WAIT, &solved)
        .await?;
    server.wait_for("read 6 cars").await?;
    Ok(())
}
