# ---- Build Stage ----
FROM rust:1 as builder
WORKDIR /app

# Cache dependencies first
COPY Cargo.toml Cargo.lock* ./
COPY src ./src
COPY .cargo ./.cargo 2>/dev/null || true

RUN cargo build --release

# ---- Runtime Stage ----
FROM gcr.io/distroless/cc-debian12:nonroot
WORKDIR /app
COPY --from=builder /app/target/release/linebot2-rs /app/linebot2-rs
USER nonroot
EXPOSE 3000
ENV RUST_LOG=info
CMD ["/app/linebot2-rs"]

