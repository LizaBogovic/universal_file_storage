FROM rust:1.88-bullseye AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations

RUN cargo build --release

FROM debian:bullseye-slim
RUN useradd -m -u 10001 appuser
WORKDIR /app

COPY --from=builder /app/target/release/universal_file_storage /usr/local/bin/universal_file_storage

ENV RUST_LOG=info
USER appuser
EXPOSE 8080

CMD ["/usr/local/bin/universal_file_storage"]
