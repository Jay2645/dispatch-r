# Builds the Dispatch-R server as a container image. See "Run Dispatch-R in a
# container" in docs/install.md.

FROM docker.io/library/rust:1.100.1-trixie@sha256:d8efef4176c256ac3b3a94cb964ce570e37906df5a818b4e8a0993a886b5932f AS build

# rust-toolchain.toml asks for the newest stable Rust (https://www.rust-lang.org/).
# The line below makes the build use the Rust that is already in the image above.
# If the line is left out, the build downloads the newest stable Rust.
ENV RUSTUP_TOOLCHAIN=$RUST_VERSION
# This setting stops dx from sending usage reports to its makers.
ENV TELEMETRY=false

RUN rustup target add wasm32-unknown-unknown

WORKDIR /source
COPY . .
RUN sh scripts/install-dx.sh /usr/local/bin \
    && dx bundle --package dispatchrr-web --profile web-page --debug-symbols false \
        --out-dir crates/dispatchrr-web/dist --locked \
    && cargo build --release --package dispatchrr-server --locked

FROM docker.io/library/debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979

# To stop a container, the container tool sends a signal to the first program in
# the container. If that program has no handler for the signal, Linux ignores the
# signal. tini (https://github.com/krallin/tini) has a handler for the signal.
# The image runs tini as the first program, and tini passes the signal to
# Dispatch-R. Then Dispatch-R stops.
RUN apt-get update \
    && apt-get install -y --no-install-recommends tini \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /source/target/release/dispatchrr-server /usr/local/bin/

# User 65534 is called "nobody" and has no administrator rights. If you leave
# `--user` out of the `docker run` command, the server runs as "nobody".
USER 65534:65534
ENTRYPOINT ["tini", "--", "dispatchrr-server", "/data"]
