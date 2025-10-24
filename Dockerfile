# syntax=docker/dockerfile:1

ARG RUST_IMAGE_VERSION=1.90-bookworm

FROM rust:${RUST_IMAGE_VERSION} AS chef

WORKDIR /app

RUN cargo install cargo-chef
COPY . .
# Prepare the recipe for dependency caching
RUN cargo chef prepare --recipe-path recipe.json

FROM rust:${RUST_IMAGE_VERSION} AS cacher
WORKDIR /app
RUN cargo install cargo-chef
COPY --from=chef /app/recipe.json recipe.json
# Build dependencies only (this layer is cached unless Cargo.toml/lock changes)
RUN cargo chef cook --release --recipe-path recipe.json

FROM rust:${RUST_IMAGE_VERSION} AS builder
WORKDIR /app
# Copy dependencies build cache
COPY --from=cacher /app/target target
COPY --from=cacher /usr/local/cargo /usr/local/cargo
# Copy source code
COPY . .
# Build the final binary
RUN cargo build --release --locked
# Optionally strip the binary to reduce size
RUN strip target/release/pokedex || true

FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
 && rm -rf /var/lib/apt/lists/*

# Copy binary
COPY --from=builder /app/target/release/pokedex /usr/local/bin/pokedex

RUN useradd -m appuser
USER appuser

# Configure container
EXPOSE 3000
STOPSIGNAL SIGINT
CMD ["pokedex"]
