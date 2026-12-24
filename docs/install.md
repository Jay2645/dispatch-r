# Install Dispatch-R

This guide builds the Dispatch-R server and opens its web page from a phone or a
computer on the same network. The page shows a heading and a line of
text. The page also shows a list of jobs. The only link in the list is named
Home.

## What you need

- A computer that stays on while people use Dispatch-R.
- [Rust](https://www.rust-lang.org/), as "Getting set up" in
  [CONTRIBUTING.md](../CONTRIBUTING.md) describes.
- `dx`, the tool of [Dioxus](https://dioxuslabs.com/). The
  [README of the web page](../crates/dispatchrr-web/README.md) has the link and
  the setting that switches off its usage reports.

## Build the program

Run both commands from the top folder of the repository:

```sh
dx bundle --package dispatchrr-web --profile web-page --debug-symbols false --out-dir crates/dispatchrr-web/dist
cargo build --release --package dispatchrr-server
```

The program is `target/release/dispatchrr-server`. The web page is inside it, so
you can copy that one file to another computer of the same type.

The page's build folders keep the files of earlier builds. Before you build the
page again, delete `crates/dispatchrr-web/dist` and `target/dx`.

## Write the settings

Make a data folder for Dispatch-R, outside your layout's folder. In the data
folder, make a text file named `install.toml`:

```toml
# The number after the colon in the web address.
port = 8080

# The names and IPv4 addresses that people type to reach this computer.
own_addresses = ["localhost", "trains.example"]
```

Replace `trains.example` with the name or the IPv4 address of this computer. Leave
out the port. A browser that uses any other address gets an empty page.

Dispatch-R answers only devices on your local network. If you reach your home
through a VPN, add the VPN's IPv4 addresses:

```toml
local_networks = ["198.51.100.0/24"]
```

## Start the server

Give the program the name of the data folder:

```sh
target/release/dispatchrr-server path/to/the/data/folder
```

The program prints each address that you can open in a browser. To stop the
server, press Ctrl+C.

## Keep the server off the internet

Dispatch-R has no sign-in yet. Anyone who can reach the server can open its page.

- Do not forward the port in your router.
- Do not put a proxy or a tunnel in front of the server. A proxy on another
  computer is just as unsafe.

In some container setups, every request seems to come from the same local
address. Dispatch-R then answers requests from the internet too. To test your
setup, open the server at an address that is not in its settings. The server
refuses the request and prints where it came from. If that is not the address of
your phone or computer, do not run Dispatch-R in that container.
