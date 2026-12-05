# syntax=docker/dockerfile:1
# Production image (SPEC-030): Rust backend + built frontend assets,
# non-root runtime, Cloud Run contract (0.0.0.0:$PORT, SIGTERM graceful).

FROM node:24-slim@sha256:f3690d9da7fcdea20facb2f14f08cbd0f6e442164d8b4bae44f11e850597b48f AS frontend
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY resources ./resources
COPY vite.config.ts tsconfig.json ./
COPY public ./public
# Vite embeds VITE_REVERB_* from .env.example defaults at build time.
COPY .env.example ./.env.example
RUN cp .env.example .env && npm run build

FROM rust:1.99-slim@sha256:f6c4a35d21dbb3c89d7a8d056c193e94fc09037f2b58dd858b09c39a47dd02d7 AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY database ./database
COPY build.rs ./
COPY resources/views ./resources/views
RUN cargo build --release --locked

FROM cgr.dev/chainguard/glibc-dynamic:latest@sha256:975a3e321b5169d7c78fcc559481eaacbe4220659c713ff4e896d9766f534f34 AS runtime
WORKDIR /app
COPY --from=builder /app/target/release/laravel-rust-saas-kit /usr/local/bin/app
COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/
COPY --from=builder /usr/share/zoneinfo /usr/share/zoneinfo
COPY --from=frontend /app/public/build ./public/build
COPY resources/views ./resources/views
COPY --chown=65534:65534 docker/empty-storage/ ./storage/
USER 65532:65532
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/app"]
