FROM uselagoon/node-24:latest AS frontend
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY vite.config.ts tsconfig.json ./
COPY resources resources
COPY public public
RUN npm run build

FROM rust:1.99.1-alpine AS backend
RUN apk add --no-cache musl-dev
WORKDIR /app
# Overrides the shared build-dir from .cargo/config.toml.
ENV CARGO_BUILD_BUILD_DIR=/app/target
COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo .cargo
COPY src src
COPY database database
RUN cargo build --release --locked

FROM uselagoon/commons:latest AS app
RUN apk add --no-cache tzdata
WORKDIR /app
COPY --from=backend /app/target/release/laravel-rust ./
COPY --from=frontend /app/public public
COPY resources/views resources/views
COPY storage storage
RUN fix-permissions /app/storage
ENV SERVER_HOST=0.0.0.0 \
    SERVER_PORT=3000 \
    DB_CONNECTION=postgres \
    SESSION_DRIVER=database \
    CACHE_STORE=database
EXPOSE 3000
CMD ["/app/laravel-rust"]

FROM app AS worker
CMD ["/app/laravel-rust", "queue:work"]
