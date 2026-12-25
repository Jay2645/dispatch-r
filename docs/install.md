# Install Dispatch-R

This guide builds the Dispatch-R server and opens its web page from a phone or a
computer on the same network. The page shows a heading and a line of
text. The page also shows a list of jobs. The only link in the list is named
Home.

You can also run the server in a container. For that, follow
[Write the settings](#write-the-settings),
[Run Dispatch-R in a container](#run-dispatch-r-in-a-container), and
[Keep the server off the internet](#keep-the-server-off-the-internet).

## What you need

- A computer that stays on while people use Dispatch-R.

To run the program directly, you also need:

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

## Run Dispatch-R in a container

If you use a container, skip "Build the program" and "Start the server". You
still need the data folder and the file `install.toml` from "Write the settings".

Use a [Linux](https://kernel.org/) computer and a container tool that runs as the
system administrator, such as [Docker](https://docs.docker.com/engine/) or
[Podman](https://podman.io/). The commands below use `docker`. With Podman, type
`sudo podman` in its place.

Build the image. Run this command from the top folder of the repository:

```sh
docker build --tag dispatchrr .
```

Then start the server:

```sh
docker run --detach --name dispatchrr --restart always \
  --publish 0.0.0.0:8080:8080 \
  --user "$(id -u):$(id -g)" \
  --volume /path/to/the/data/folder:/data:ro \
  dispatchrr
```

- Replace `/path/to/the/data/folder` with the full path of your data folder.
- If you chose another port in `install.toml`, write that port in place of both
  `8080`s.
- The `--user` line lets the server read your data folder.
- If your computer uses [SELinux](https://github.com/SELinuxProject/selinux),
  write `:ro,z` in place of `:ro`.
- With Podman, also run `sudo systemctl enable podman-restart.service`. Without
  it, the server does not start again after the computer restarts.

`docker logs dispatchrr` shows the addresses that you can open in a browser.
`docker stop dispatchrr` stops the server until the computer restarts. To stop
the server for good, run `docker rm --force dispatchrr`. After you change
`install.toml`, run `docker restart dispatchrr`.

To update Dispatch-R, run `git pull` in your copy of the repository. Then build
the image again. After that, run `docker rm --force dispatchrr` and start the
server as above.

## Keep the server off the internet

Dispatch-R has no sign-in yet. Anyone who can reach the server can open its page.

- Do not forward the port in your router.
- Do not put a proxy or a tunnel in front of the server. A proxy on another
  computer is just as unsafe.

Some container setups hide where a request came from. A request from the
internet then seems to come from your home. Dispatch-R answers such a request. If
you use a container:

- Do not leave out `0.0.0.0:` in the `docker run` command. If you leave it out,
  Docker also listens for IPv6. Every IPv6 request then seems to come from your
  home.
- Do not use the "rootless" mode of your container tool. That mode can hide
  where a request came from.

Then test your setup:

1. Run `docker port dispatchrr`. It has to print one line, and that line has to
   end in `0.0.0.0:8080`. If you chose another port, look for your port in place
   of `8080`. If a second line holds `[::]`, Docker also listens for IPv6.
2. In `install.toml`, change the `own_addresses` line to
   `own_addresses = ["localhost"]`. Then run `docker restart dispatchrr`.
3. In the browser on your phone, type the computer's IP address, a colon, and
   the port. The page should stay empty, because the server refuses that address.
4. Run `docker logs dispatchrr`. The server printed a line with the address that
   the request came from. That address has to be your phone's IP address. The
   phone's Wi-Fi settings show the phone's IP address.
5. Change the `own_addresses` line in `install.toml` back to the line that you
   had before. Then run `docker restart dispatchrr`.

If step 1 shows `[::]`, or if the address in step 4 is not your phone's address,
your container setup is not safe for Dispatch-R. In that case, run
`docker rm --force dispatchrr`.
