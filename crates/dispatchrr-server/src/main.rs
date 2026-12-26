//! Starts the Dispatch-R server. The server reads its settings from the files
//! `install.toml` and `layout.toml` in the data folder. It then opens the
//! layout and sends the web page and the list of cars and locomotives to
//! browsers.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

use std::error::Error;
use std::fmt::Display;
use std::io::ErrorKind;
use std::net::{Ipv4Addr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{env, fs, io};

use dispatchrr_equipment::LayoutSettings;
use dispatchrr_equipment_server::read_settings;
use dispatchrr_jmri_storage::JmriStorage;
use dispatchrr_server::layout_refresh::start_refreshing;
use dispatchrr_server::open_layout::OpenLayout;
use dispatchrr_server_shell::data_folder::{DataFolderPlace, data_folder_warning};
use dispatchrr_server_shell::install_settings::read_install_settings;
use dispatchrr_server_shell::layout_access::LayoutAccess;
use dispatchrr_server_shell::prepared_answer::prepared_answer;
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
    let data_folder = PathBuf::from(data_folder);

    // TODO: Show this warning on the screen too, with its words in the
    // translation files. A person who opens Dispatch-R from an icon does not
    // read the log.
    if let Some(warning) = data_folder_warning(&data_folder, DataFolderPlace::of(&data_folder)) {
        tracing::warn!("{warning}");
    }

    let settings = read_file(&data_folder.join("install.toml"), read_install_settings)?;
    let layout_settings = read_layout_settings(&data_folder.join("layout.toml"))?;

    // TODO: Listen on IPv6 too. Some networks have only IPv6 addresses.
    let port = settings.port;
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port))
        .map_err(|error| format!("Dispatch-R cannot use port {port}: {error}"))?;
    // If the settings have port 0, the computer picks a free port.
    let port = listener.local_addr()?.port();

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
    let (items, items_router) = prepared_answer("/api/v0/equipment/items");
    start_refreshing(layout, layout_settings, items)?;
    let pages = web_page::<Page>().merge(items_router);

    serve(listener, settings.plain_http, pages).await?;
    Ok(())
}

// If `layout.toml` is missing, the server starts without the layout's settings.
fn read_layout_settings(file: &Path) -> io::Result<Option<LayoutSettings>> {
    match read_file(file, read_settings) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        settings => settings.map(Some),
    }
}

fn read_file<T, E: Display>(
    file: &Path,
    read_text: impl FnOnce(&str) -> Result<T, E>,
) -> io::Result<T> {
    let name = file.display();
    let text = fs::read_to_string(file).map_err(|error| {
        let problem = format!("Dispatch-R cannot read {name}: {error}");
        io::Error::new(error.kind(), problem)
    })?;
    read_text(&text)
        .map_err(|error| io::Error::other(format!("{name} has a mistake in it: {error}")))
}
