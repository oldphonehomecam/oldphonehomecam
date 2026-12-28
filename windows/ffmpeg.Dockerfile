# ffmpeg.exe, from Debian's own sources: H.264 (x264), text on pictures (freetype), webcams, RTSP.
FROM debian:bookworm-slim
SHELL ["/bin/bash", "-o", "pipefail", "-c"]
RUN sed -i 's/^Types: deb$/Types: deb deb-src/' /etc/apt/sources.list.d/debian.sources && apt-get update \
 && apt-get install -y --no-install-recommends gcc-mingw-w64-x86-64 g++-mingw-w64-x86-64 nasm make pkg-config dpkg-dev ca-certificates xz-utils gcc libc6-dev \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /b
RUN apt-get update && apt-get source --download-only x264 freetype ffmpeg && for d in ./*.dsc; do dpkg-source --skip-patches -x "$d"; done; rm -rf ./*.asc /var/lib/apt/lists/*; ls
ENV H=x86_64-w64-mingw32 P=/w
RUN cd x264-* && ./configure --host=$H --cross-prefix=$H- --prefix=$P --enable-static --disable-cli --disable-opencl && make -j"$(nproc)" install-lib-static
RUN cd freetype-* && (test -f configure || tar xf freetype-2*.tar.*); F=$(find /b -maxdepth 1 -type d -name 'freetype-*' | head -1); D=$(find "$F" -maxdepth 2 -name configure -printf '%h\n' | head -1); cd "$D" \
 && ./configure --host=$H --prefix=$P --enable-static --disable-shared --with-zlib=no --with-bzip2=no --with-png=no --with-harfbuzz=no --with-brotli=no && make -j"$(nproc)" install
RUN cd ffmpeg-* && PKG_CONFIG_LIBDIR=$P/lib/pkgconfig ./configure --arch=x86_64 --target-os=mingw32 --cross-prefix=$H- --pkg-config=pkg-config --pkg-config-flags=--static \
   --prefix=/out --disable-autodetect --disable-doc --disable-debug --disable-ffplay --disable-ffprobe --enable-gpl --enable-libx264 --enable-libfreetype --enable-schannel --enable-w32threads \
   --extra-cflags=-I$P/include --extra-ldflags="-L$P/lib -static" \
 && make -j"$(nproc)" && make install && $H-strip /out/bin/ffmpeg.exe && ls -la /out/bin && cat VERSION RELEASE 2>/dev/null; ls /b/*.dsc > /out/sources.txt
