FROM rust:latest as builder

ARG FEATURES=""

RUN apt-get update && apt-get install -y \
    protobuf-compiler \
    pkg-config \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY Cargo.toml Cargo.lock ./

COPY src ./src

COPY proto ./proto

COPY build.rs ./

RUN if [ -z "$FEATURES" ]; then \
      cargo build --release; \
    else \
      cargo build --release --features "$FEATURES"; \
    fi

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/echo_grid /app/echo_grid

EXPOSE 3000

CMD ["./echo_grid"]