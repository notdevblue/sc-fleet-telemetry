# syntax=docker/dockerfile:1

FROM rust:1.83-bookworm AS builder
WORKDIR /src

COPY Cargo.toml Cargo.lock ./
COPY shared ./shared
COPY server ./server
COPY client ./client

RUN cargo build --release -p sc-fleet-relay

FROM debian:bookworm-slim
RUN useradd --system --uid 10001 --no-create-home relay
COPY --from=builder /src/target/release/sc-fleet-relay /usr/local/bin/sc-fleet-relay
USER relay
EXPOSE 3001
ENTRYPOINT ["/usr/local/bin/sc-fleet-relay"]
