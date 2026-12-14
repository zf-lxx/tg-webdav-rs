# syntax=docker/dockerfile:1
FROM rust:1.81-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock* ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/tg-webdav-rs /usr/local/bin/tg-webdav-rs
VOLUME ["/data", "/config"]
ENV TDLIB_DB=/data
ENV LISTEN=0.0.0.0:8080
EXPOSE 8080
ENTRYPOINT ["tg-webdav-rs"]
CMD ["--config", "/config/config.toml"]
