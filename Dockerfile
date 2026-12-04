FROM rust:1.92-alpine AS builder

RUN apk add --no-cache musl-dev

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates

# -p: only vnu-cli's features, so vnu-oracle's OpenSSL reqwest is not built.
RUN cargo build --release -p vnu-cli --bin vnu

# Ultra-minimal Alpine image (~7 MB total)
FROM alpine:3.21

COPY --from=builder /app/target/release/vnu /usr/local/bin/vnu

ENV VNU_BIND_ADDR=0.0.0.0
# mimalloc: commit arena memory as it is used and give freed pages back at once.
# Under load this halves the server's RSS, at no measurable CPU cost.
ENV MIMALLOC_ARENA_EAGER_COMMIT=0 MIMALLOC_PURGE_DELAY=0
EXPOSE 8888

ENTRYPOINT ["vnu"]
CMD ["--server", "8888"]
