FROM rust:slim AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release
FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/epvalid /usr/local/bin/epvalid
EXPOSE 9000
CMD ["epvalid", "--server", "0.0.0.0:9000"]
