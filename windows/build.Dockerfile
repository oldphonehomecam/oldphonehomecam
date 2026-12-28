# Builds the programs for Windows, and the installer (bin/package windows).
ARG RUST
FROM rust:${RUST}-bookworm
RUN apt-get update && apt-get install -y --no-install-recommends gcc-mingw-w64-x86-64 g++-mingw-w64-x86-64 nsis && rm -rf /var/lib/apt/lists/*
RUN rustup target add x86_64-pc-windows-gnu
