FROM rust:1-bookworm AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential cmake ninja-build git ca-certificates \
    curl zip unzip tar clang lld libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev \
    pkg-config \
    && rm -rf /var/lib/apt/lists/*

ENV VCPKG_ROOT=/root/vcpkg
RUN git clone --filter=blob:none https://github.com/microsoft/vcpkg.git /root/vcpkg \
    && /root/vcpkg/bootstrap-vcpkg.sh --disableMetrics

ARG MXL_TARGET_ARCH=native

WORKDIR /mxl-build
RUN git clone --depth 1 https://github.com/dmf-mxl/mxl . \
    && cmake -B build -G Ninja \
       -DCMAKE_BUILD_TYPE=Release \
       -DCMAKE_INSTALL_PREFIX=/usr/local \
       -DCMAKE_TOOLCHAIN_FILE=$VCPKG_ROOT/scripts/buildsystems/vcpkg.cmake \
       -DMXL_TARGET_ARCH=${MXL_TARGET_ARCH} \
    && cmake --build build -j"$(nproc)" \
    && cmake --install build \
    && ldconfig

WORKDIR /mxl-gts-generator-build
COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build 

FROM debian:bookworm-slim

COPY --from=builder /usr/local /usr/local
RUN ldconfig

COPY --from=builder /mxl-gts-generator-build/target/debug/mxl-gts-generator /usr/local/bin/mxl-gts-generator

ENTRYPOINT ["mxl-gts-generator"]
