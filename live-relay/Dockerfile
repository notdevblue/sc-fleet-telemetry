# syntax=docker/dockerfile:1

FROM rust:1.83-bookworm AS builder
WORKDIR /src

COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY live-relay ./live-relay
COPY agent ./agent

RUN cargo build --release -p live-relay

FROM debian:bookworm-slim
RUN useradd --system --uid 10001 --no-create-home relay
COPY --from=builder /src/target/release/live-relay /usr/local/bin/live-relay
USER relay
EXPOSE 3001
ENTRYPOINT ["/usr/local/bin/live-relay"]
