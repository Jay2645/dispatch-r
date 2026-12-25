# The web page of Dispatch-R

This [Rust](https://www.rust-lang.org/) program runs in the browser and draws
Dispatch-R's screens with [Dioxus](https://dioxuslabs.com/).

First, install the Dioxus tool, `dx`, as the
[Dioxus guide](https://dioxuslabs.com/learn/0.7/getting_started/) describes.
The tool sends usage reports to its makers. To switch the reports off, run
`dx config set disable-telemetry true`, or set the environment variable
`TELEMETRY` to `false`.

To open the page, run this command from the top folder of the repository:

```sh
dx serve --package dispatchrr-web
```

The shop is the only job on the page. To see a page with a full list of jobs, run
this command:

```sh
dx serve --web --package dispatchrr-web-shell --example every_job
```

[docs/install.md](../../docs/install.md) builds the small version that a phone
downloads and puts it in the server.
