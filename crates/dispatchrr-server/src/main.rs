//! Starts the Dispatch-R server. The server reads its settings from the file
//! `install.toml` in the data folder. It then opens the layout and sends the
//! web page to browsers.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

use std::error::Error;
use std::net::{Ipv4Addr, TcpListener};
use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, fs};

use dispatchrr_jmri_storage::JmriStorage;
use dispatchrr_server::layout_refresh::start_refreshing;
use dispatchrr_server::open_layout::OpenLayout;
use dispatchrr_server_shell::install_settings::read_install_settings;
use dispatchrr_server_shell::layout_access::LayoutAccess;
use dispatchrr_server_shell::web_page::web_page;
use dispatchrr_server_shell::web_server::serve;
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../dispatchrr-web/dist/public"]
#[allow_missing = true]
struct Page;

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt().init();

    if let Err(problem) = run().await {
        tracing::error!("{problem}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

async fn run() -> Result<(), Box<dyn Error>> {
    let data_folder = env::args_os()
        .nth(1)
        .ok_or("usage: dispatchrr-server DATA_FOLDER")?;
    let settings_file = PathBuf::from(data_folder).join("install.toml");
    let name = settings_file.display();
    let text = fs::read_to_string(&settings_file)
        .map_err(|error| format!("Dispatch-R cannot read {name}: {error}"))?;
    let settings = read_install_settings(&text)
        .map_err(|error| format!("{name} has a mistake in it: {error}"))?;

    // TODO: Listen on IPv6 too. Some networks have only IPv6 addresses.
    let port = settings.port;
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port))
        .map_err(|error| format!("Dispatch-R cannot use port {port}: {error}"))?;

    if Page::iter().next().is_none() {
        tracing::warn!(
            "the web page is missing from this program; build the page, then build the server again"
        );
    }

    for address in &settings.plain_http.own_addresses {
        tracing::info!("open http://{address}:{port} in a browser");
    }

    // TODO: Let a person approve a network share. See section 2 of
    // `docs/architecture/0006-reading-and-saving-a-layout.md`.
    let access = LayoutAccess::new(settings.layout_folder, vec![]);
    // TODO: Add settings for the four values of `JmriStorage`.
    // [JMRI](https://www.jmri.org) can save settings that apply to only one
    // computer. It can also save a path that starts with a prefix, such as
    // `home:`. If a layout uses either one, the server needs these values.
    let layout = OpenLayout::new(Box::new(JmriStorage::default()), access);
    start_refreshing(layout)?;

    serve(listener, settings.plain_http, web_page::<Page>()).await?;
    Ok(())
}
