FROM rust:1-trixie AS builder

WORKDIR /app

COPY . .

RUN cargo build --release

FROM debian:trixie-slim AS runtime

RUN apt-get update && \
    apt-get install -y --no-install-recommends \
    ca-certificates && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/randimg /app/randimg

CMD ["/app/randimg"]
