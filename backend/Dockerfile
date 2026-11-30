FROM rust:1-slim-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY .sqlx ./.sqlx
COPY migrations ./migrations
COPY src ./src
# Les macros sqlx::query! utilisent le cache .sqlx : pas de base requise au build.
ENV SQLX_OFFLINE=true
RUN cargo build --release --bin backend

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home app
COPY --from=build /app/target/release/backend /usr/local/bin/backend
USER app
EXPOSE 3000
CMD ["backend"]
