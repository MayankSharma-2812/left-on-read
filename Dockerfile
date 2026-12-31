FROM rust:1-bookworm AS builder
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src src
RUN cargo build --release --locked

FROM cgr.dev/chainguard/git@sha256:8a06c2f0673816ac3985a79b3c0a39517d155f3e0c78cab03357e08145ec32c2
COPY --from=builder /build/target/release/left-on-read /usr/bin/left-on-read
ENV GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=safe.directory GIT_CONFIG_VALUE_0=/work
WORKDIR /work
ENTRYPOINT ["/usr/bin/left-on-read"]
