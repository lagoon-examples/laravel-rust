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
COPY Cargo.toml Cargo.lock build.rs ./
COPY src src
COPY database database
# The cache mounts keep downloaded crates and compiled dependencies between
# builds, so a code change rebuilds only the application. target/ isn't part
# of the image, so the binary is copied out of it.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked && \
    cp target/release/laravel-rust /usr/local/bin/laravel-rust

FROM uselagoon/commons:latest AS app
RUN apk add --no-cache tzdata
WORKDIR /app
COPY --from=backend /usr/local/bin/laravel-rust ./
COPY --from=frontend /app/public public
COPY resources/views resources/views
COPY storage storage
RUN fix-permissions /app/storage
ENV SERVER_HOST=0.0.0.0 \
    SERVER_PORT=3000 \
    SESSION_DRIVER=database \
    CACHE_STORE=database
EXPOSE 3000
CMD ["/app/laravel-rust"]

FROM app AS worker
CMD ["/app/laravel-rust", "queue:work"]
