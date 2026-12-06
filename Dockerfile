FROM rust:1-bookworm AS builder

WORKDIR /app
RUN rustup target add wasm32-unknown-unknown
RUN cargo install wasm-bindgen-cli --version 0.2.118

COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app

COPY --from=builder /app/target/release/borealium /app/borealium
COPY --from=builder /app/static /app/static
COPY --from=builder /app/locales /app/locales
COPY --from=builder /app/resources /app/resources
COPY --from=builder /app/content /app/content
COPY --from=builder /app/data /app/data

ENV PORT=8000
EXPOSE 8000

CMD ["/app/borealium"]
