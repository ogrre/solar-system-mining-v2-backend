FROM rust:1.100-bookworm AS rust-builder

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends build-essential cmake pkg-config \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo ./.cargo
COPY src ./src
COPY database ./database

RUN cargo build --locked --release

FROM node:24-bookworm-slim AS frontend-assets

WORKDIR /app

COPY package.json package-lock.json ./
RUN npm ci

COPY resources ./resources
COPY public ./public
COPY vite.config.ts tsconfig.json ./
RUN npm run build

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=rust-builder /app/target/release/solar-system-mining-backend /usr/local/bin/solar-system-mining-backend
COPY --from=frontend-assets /app/public ./public
COPY --chown=10001:10001 resources/views ./resources/views
COPY --chown=10001:10001 storage ./storage

RUN mkdir -p storage/app storage/framework/cache storage/framework/sessions storage/framework/views storage/logs \
    && chown -R 10001:10001 storage

ENV APP_BASE_PATH=/app \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000

USER 10001:10001

EXPOSE 8000

ENTRYPOINT ["/usr/local/bin/solar-system-mining-backend"]
