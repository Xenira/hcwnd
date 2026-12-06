ARG REGISTRY=repoflow.iserv.eu/iserv/docker-hub

FROM ${REGISTRY}/rust:alpine AS chef
USER root
RUN <<EOL
set -e
apk update
apk add --no-cache openssl-dev musl-dev libpq-dev
cargo install cargo-chef --locked
EOL
WORKDIR /app

FROM ${REGISTRY}/rust AS dx-chef
USER root
RUN cargo install cargo-chef --locked
RUN curl -L --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash
RUN rustup target add wasm32-unknown-unknown
WORKDIR /app

FROM ${REGISTRY}/chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json --bin server

FROM ${REGISTRY}/dx-chef AS dx-planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM ${REGISTRY}/chef AS server-builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release
RUN cargo build --release --bin server

FROM ${REGISTRY}/dx-chef AS web-builder
COPY --from=dx-planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json --no-build
COPY . .
RUN cargo binstall dioxus-cli --no-confirm
RUN dx bundle --web --package web --fullstack false --release --debug-symbols false

FROM ${REGISTRY}/alpine AS combiner
WORKDIR /app
COPY --from=server-builder /app/target/release/server ./server
COPY --from=web-builder /app/target/dx/web/release/web/public ./public

FROM ${REGISTRY}/alpine
WORKDIR /app
USER 1000
COPY --from=combiner /app .

FROM ${REGISTRY}/golang:1.27.1-alpine AS swapbook-builder
RUN go install github.com/Aejkatappaja/swapbook/cmd/swapbook@v0.6.0

FROM ${REGISTRY}/alpine AS swapbook
WORKDIR /app
COPY --from=swapbook-builder /go/bin/swapbook /usr/local/bin/swapbook
ENTRYPOINT ["/usr/local/bin/swapbook"]

FROM ${REGISTRY}/rustfs/rc:latest AS rustfs
USER root
RUN apk add --no-cache jq openssl
COPY --chmod=755 rustfs.entrypoint.sh /entrypoint.sh
COPY ./storage /storage
ENTRYPOINT ["/entrypoint.sh"]
