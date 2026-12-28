# Minimal container image for Old Phone Home Cam: a single static musl binary with the
# precompressed web app embedded (~7 MB final image, FROM scratch).
#
# Build:
#   docker build -t homecam .
# Run (host network recommended so phones find the home via mDNS):
#   docker run -d --name homecam --network=host -v homecam-data:/data --restart=unless-stopped homecam
# Or with port mapping:
#   docker run -d --name homecam -p 8766:8766 -p 8767:8767 -v homecam-data:/data --restart=unless-stopped homecam

ARG RUST=1.100.1
FROM rust:${RUST}-bookworm AS web-builder
ARG WASM_BINDGEN_VER=0.2.130
RUN apt-get update && apt-get install -y --no-install-recommends binaryen brotli gzip \
 && rm -rf /var/lib/apt/lists/* \
 && rustup target add wasm32-unknown-unknown \
 && cargo install --locked wasm-bindgen-cli --version "${WASM_BINDGEN_VER}"
WORKDIR /src
COPY Cargo.toml ./
COPY crates/ crates/
COPY web/ web/
RUN RUSTUP_TOOLCHAIN_DIR="$(dirname "$(rustup which rustc)")/.." /src/web/build.sh /web-dist

FROM rust:${RUST}-alpine AS bin-builder
RUN apk add --no-cache musl-dev
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates/ crates/
COPY --from=web-builder /web-dist /web-dist
RUN HOMECAM_WEB_DIR=/web-dist RUSTFLAGS="-C target-feature=+crt-static" \
    cargo build --release --locked -p homecamd --bin homecamd --features embed-web \
 && cp target/release/homecamd /homecamd

# Runtime: pure static binary + embedded web UI + embedded webpki-roots (zero OS libraries needed)
FROM scratch
COPY --from=bin-builder /homecamd /homecamd
ENV STORE_DIR=/data \
    HOME_ID=home \
    HTTP_ADDR=0.0.0.0:8766 \
    HTTPS_ADDR=0.0.0.0:8767 \
    NAMES_SERVER=https://api.oldphonehomecam.com
VOLUME ["/data"]
EXPOSE 8766 8767
ENTRYPOINT ["/homecamd", "computer"]
