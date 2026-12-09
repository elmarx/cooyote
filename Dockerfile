FROM lukemathwalker/cargo-chef:latest-rust-1.100 AS chef
WORKDIR /usr/src/cooyote

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /usr/src/cooyote/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json

COPY . .
RUN cargo build --release --locked

FROM gcr.io/distroless/cc-debian13:nonroot

LABEL org.opencontainers.image.title="cooyote" \
      org.opencontainers.image.description="Prometheus Exporter and MQTT exporter for TFA Dorstman Co2 Sensor" \
      org.opencontainers.image.source="https://github.com/elmarx/cooyote"

WORKDIR /

COPY --from=builder /usr/src/cooyote/target/release/cooyote /

EXPOSE 8080
ENTRYPOINT ["/cooyote"]
