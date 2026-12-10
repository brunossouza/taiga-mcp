# syntax=docker/dockerfile:1

# --- dependency cache -------------------------------------------------------
FROM rust:bookworm AS chef
RUN cargo install cargo-chef --locked
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release --bin taiga-mcp

# --- runtime ----------------------------------------------------------------
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home taiga

COPY --from=builder /app/target/release/taiga-mcp /usr/local/bin/taiga-mcp

USER taiga
EXPOSE 8080
ENTRYPOINT ["taiga-mcp"]
CMD ["--transport", "http", "--bind", "0.0.0.0:8080"]
