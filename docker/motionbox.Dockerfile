# motionbox: periods with movement + one picture each, from recorded video.
#   docker build -t motionbox -f docker/motionbox.Dockerfile .      (from the repository root)
# Final image = scratch + two static binaries (a minimal ffmpeg and motionbox). No shell, no libc, no OS.

# 1) ffmpeg with only what motionbox uses: read video files, decode, shrink to gray, draw boxes, save JPEG
FROM alpine:3.24 AS ffmpeg
ARG FFMPEG_VERSION=9.1
ARG FFMPEG_SHA256=1a4d394ae63d190a526cd052eb4415c156b5c5e2df37efab41a7de0b8fde2433
RUN apk add --no-cache build-base nasm curl xz
WORKDIR /src
RUN curl -fsSLO https://ffmpeg.org/releases/ffmpeg-${FFMPEG_VERSION}.tar.xz \
 && echo "${FFMPEG_SHA256}  ffmpeg-${FFMPEG_VERSION}.tar.xz" | sha256sum -c - \
 && tar xf ffmpeg-${FFMPEG_VERSION}.tar.xz && mv ffmpeg-${FFMPEG_VERSION} ffmpeg
WORKDIR /src/ffmpeg
RUN ./configure \
      --disable-everything --disable-autodetect --disable-programs --enable-ffmpeg \
      --disable-doc --disable-network --disable-debug --disable-shared --enable-static \
      --extra-ldflags=-static --pkg-config-flags=--static \
      --enable-protocol=file,pipe \
      --enable-demuxer=mov,matroska,avi,mpegts,mjpeg,h264,hevc \
      --enable-parser=h264,hevc,mjpeg,mpeg4video,vp8,vp9 \
      --enable-decoder=h264,hevc,mjpeg,mpeg4,vp8,vp9 \
      --enable-filter=fps,scale,format,null,trim,drawbox,crop,transpose,hflip,vflip \
      --enable-encoder=rawvideo,mjpeg \
      --enable-muxer=rawvideo,image2 \
      --enable-swscale --enable-avfilter \
 && make -j"$(nproc)" ffmpeg && strip ffmpeg && ./ffmpeg -hide_banner -version | head -1

# 2) motionbox, fully static (musl). Build context: the repository root.
FROM alpine:3.24 AS build
RUN apk add --no-cache cargo
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN RUSTFLAGS="-C target-feature=+crt-static" cargo build --release --locked -p motionbox --bin motionbox

# 3) the image
FROM scratch
COPY --from=ffmpeg /src/ffmpeg/ffmpeg /ffmpeg
COPY --from=build /src/target/release/motionbox /motionbox
USER 65534:65534
ENTRYPOINT ["/motionbox"]
CMD ["--watch", "/in", "/out"]
