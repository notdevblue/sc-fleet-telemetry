# syntax=docker/dockerfile:1

FROM rust:1.83-bookworm AS builder
WORKDIR /src

COPY Cargo.toml Cargo.lock ./
COPY framework ./framework
COPY domain ./domain
COPY apps ./apps

RUN cargo build --release -p relay

FROM debian:bookworm-slim
RUN useradd --system --uid 10001 --no-create-home relay
COPY --from=builder /src/target/release/relay /usr/local/bin/relay
USER relay
EXPOSE 3001
ENTRYPOINT ["/usr/local/bin/relay"]
