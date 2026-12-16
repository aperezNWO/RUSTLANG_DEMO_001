# Build Stage - Use the latest stable Rust toolchain on Alpine
FROM rust:alpine AS builder

RUN apk add --no-cache musl-dev build-base pkgconfig openssl-dev

WORKDIR /app

# Copy manifests first to leverage Docker layer caching
COPY Cargo.toml Cargo.loc[k] ./

# Copy source code and build release binary
COPY src ./src
RUN cargo build --release

# Final Stage
FROM alpine:latest

WORKDIR /app

RUN apk add --no-cache ca-certificates libgcc

# Ensure structured tracing logs are emitted reliably at info level by default
ENV RUST_LOG=info,rust_ping_api=info,rust_demo_001=info,tower_http=info

# Copy compiled binary from builder
COPY --from=builder /app/target/release/rust-ping-api /app/rust-ping-api

EXPOSE 8080

CMD ["./rust-ping-api"]
