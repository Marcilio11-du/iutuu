# syntax=docker/dockerfile:1

# 1. Assets do front-end (Vite Plus).
FROM node:25-slim AS assets
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
COPY public ./public
RUN npm run build

# 2. Binário em modo release. As dependências compilam numa camada própria,
#    para só recompilarem quando o Cargo.toml ou o Cargo.lock mudam.
FROM rust:1-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
RUN mkdir -p src database/migrations database/schema database/seeders \
    && touch src/lib.rs \
    && echo 'fn main() {}' > src/main.rs \
    && cargo build --release --locked
COPY src ./src
COPY database ./database
RUN touch src/lib.rs src/main.rs && cargo build --release --locked

# 3. Imagem final: binário, assets, vistas e a pasta storage.
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --home-dir /app --shell /usr/sbin/nologin iutuu
WORKDIR /app
COPY --from=build /app/target/release/iutuu ./iutuu
COPY --from=assets /app/public ./public
COPY resources/views ./resources/views
COPY storage ./storage
RUN chown -R iutuu:iutuu /app
USER iutuu

ENV APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000
EXPOSE 8000

# A aplicação responde 200 em /up quando está pronta.
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8000/up || exit 1

CMD ["./iutuu"]
