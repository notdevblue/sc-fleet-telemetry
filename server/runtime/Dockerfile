# syntax=docker/dockerfile:1

FROM rust:1.83-bookworm AS builder
WORKDIR /src

COPY Cargo.toml Cargo.lock ./
COPY shared ./shared
COPY server ./server
COPY client ./client
COPY adapters ./adapters

RUN cargo build --release -p server-runtime

FROM debian:bookworm-slim
RUN useradd --system --uid 10001 --no-create-home server
COPY --from=builder /src/target/release/server-runtime /usr/local/bin/server-runtime
USER server
EXPOSE 3001
ENTRYPOINT ["/usr/local/bin/server-runtime"]
