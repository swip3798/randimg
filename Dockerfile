FROM rust:1.95-bullseye AS builder

WORKDIR /app

# Now copy the real source code
COPY . .

RUN cargo build --release

# ---- Runtime Stage ----
FROM debian:bullseye-slim AS runtime

RUN apt-get update && \
    apt-get install -y --no-install-recommends \
        ca-certificates && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/randimg /app/randimg

CMD ["/app/randimg"]
