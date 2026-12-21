FROM rust:1.92-slim-bookworm AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY assets ./assets
COPY src ./src

# Headless Linux server build (no desktop GUI crates needed)
ENV RUSTFLAGS="--remap-path-prefix=/usr/local/cargo=/cargo --remap-path-prefix=/app=."
RUN cargo build --locked --release --no-default-features

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/trk /usr/local/bin/trk

# When binding 0.0.0.0 inside Docker, pass -e TRK_TOKEN=... (required unless
# TRK_ALLOW_INSECURE_NO_AUTH=true) and publish on loopback: -p 127.0.0.1:3456:3456
ENV TRK_HOST=0.0.0.0
ENV TRK_PORT=3456
ENV TRK_DB=/data/track.db

VOLUME ["/data"]
EXPOSE 3456

ENTRYPOINT ["trk", "serve"]
