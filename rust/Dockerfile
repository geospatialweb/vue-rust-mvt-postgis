# syntax=docker/dockerfile:1
FROM rust:slim AS build
WORKDIR /usr/src/app
COPY . .
# Build statically-linked binary in release mode & cache dependent crates for subsequent builds
RUN --mount=type=cache,target=/usr/local/cargo,from=rust:slim,source=/usr/local/cargo \
    --mount=type=cache,target=target \
    cargo build --release && mv ./target/release/vue-rust-mvt-postgis .

FROM debian:trixie-slim AS app
WORKDIR /usr/local/bin
COPY --from=build /usr/src/app/.env .
COPY --from=build /usr/src/app/vue-rust-mvt-postgis .
RUN useradd -ms /bin/bash app
USER app
CMD ["./vue-rust-mvt-postgis"]
