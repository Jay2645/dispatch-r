//! Cargo runs this file before it builds the server.

fn main() {
    // The web page is built into the server program. When the page changes,
    // Cargo has to build the server again.
    println!("cargo::rerun-if-changed=../dispatchrr-web");
}
