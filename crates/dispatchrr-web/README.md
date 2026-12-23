# The web page of Dispatch-R

This [Rust](https://www.rust-lang.org/) program runs in the browser and draws
Dispatch-R's screens with [Dioxus](https://dioxuslabs.com/).

First, install the Dioxus tool, `dx`, as the
[Dioxus guide](https://dioxuslabs.com/learn/0.7/getting_started/) describes.
The tool sends usage reports to its makers. To switch the reports off, run
`dx config set disable-telemetry true`.

To open the page, run this command from the top folder of the repository:

```sh
dx serve --package dispatchrr-web
```

This command builds the small version that a phone downloads:

```sh
dx bundle --package dispatchrr-web --profile web-page --debug-symbols false
```
