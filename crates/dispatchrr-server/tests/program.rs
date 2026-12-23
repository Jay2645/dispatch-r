//! Runs the real server program and sends requests to it over the network.

use std::error::Error;
use std::fs;
use std::net::TcpListener;
use std::path::Path;
use std::process::Stdio;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::net::TcpStream;
use tokio::process::{Child, ChildStdout, Command};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

struct Server {
    program: Child,
    log: Lines<BufReader<ChildStdout>>,
}

fn start(data_folder: &Path, settings: &str) -> TestResult<Server> {
    fs::write(data_folder.join("install.toml"), settings)?;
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
    async fn wait_for(&mut self, words: &str) -> TestResult {
        while let Some(line) = self.log.next_line().await? {
            if line.contains(words) {
                return Ok(());
            }
        }

        Err(format!("the server stopped before it printed {words:?}").into())
    }
}

async fn answer_to(port: u16, host: &str) -> TestResult<String> {
    let mut browser = TcpStream::connect(("127.0.0.1", port)).await?;
    let request = format!("GET / HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
    browser.write_all(request.as_bytes()).await?;
    let mut answer = String::new();
    browser.read_to_string(&mut answer).await?;
    Ok(answer)
}

#[tokio::test]
async fn the_server_answers_at_its_own_address_only() -> TestResult {
    let data_folder = tempfile::tempdir()?;
    let port = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
    let settings = format!("port = {port}\nown_addresses = [\"trains.example\"]");
    let mut server = start(data_folder.path(), &settings)?;
    server
        .wait_for(&format!("http://trains.example:{port}"))
        .await?;

    // TODO: Build the web page in the automatic checks, then test the words on
    // the page. The server answers 404 if the page is missing.
    let answer = answer_to(port, "trains.example").await?;
    let page_or_none = ["HTTP/1.1 200", "HTTP/1.1 404"];
    assert!(
        page_or_none.iter().any(|status| answer.starts_with(status)),
        "{answer}"
    );

    let refusal = answer_to(port, "attacker.example").await?;
    assert!(refusal.starts_with("HTTP/1.1 403"), "{refusal}");

    Ok(())
}

#[tokio::test]
async fn the_server_stops_if_its_settings_have_a_mistake() -> TestResult {
    let data_folder = tempfile::tempdir()?;
    let mut server = start(data_folder.path(), "port = 8080\nown_adresses = []")?;
    server.wait_for("line 2").await?;
    assert!(!server.program.wait().await?.success());

    Ok(())
}
