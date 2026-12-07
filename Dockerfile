FROM rust:1.100-slim AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev ca-certificates && rm -rf /var/lib/apt/lists/*
COPY . .
RUN cargo build --release

FROM debian:trixie-slim
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/mw-arsy-cli /usr/local/bin/mw-arsy-cli
COPY --from=builder /app/config /app/config
ENV RUST_LOG=info
EXPOSE 5150
CMD ["mw-arsy-cli", "start"]
