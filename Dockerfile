# syntax=docker/dockerfile:1
# Multi-stage build (constitution Principles VIII and X, research R13): every compile,
# code-generation, and asset step runs here; the runtime image holds only release artifacts.

ARG NODE_IMAGE=node:24.22.1-alpine@sha256:06d7adf3e0ef61a13f1d28682726366f97a15aa1888c934d3ecec86c33918b53
ARG RUST_IMAGE=rust:1.100.1-alpine@sha256:18f976945a72e7862f00f6aa3b3c96e4abb0db4316dbb098498b0eb1b936c915
ARG RUNTIME_IMAGE=gcr.io/distroless/static:nonroot@sha256:8ce6dd87e9823c5b48dcfb2c8604714ccb351ce59607327bcc4957448da279b5

# --- UI: generated client, limits, messages, prerendered bundle, precompressed assets ---------
FROM ${NODE_IMAGE} AS ui-build
WORKDIR /src/ui
COPY ui/package.json ui/package-lock.json ./
RUN --mount=type=cache,target=/root/.npm npm ci --no-audit --no-fund
COPY openapi/ /src/openapi/
COPY ui/ ./
RUN npm run generate && npm run build

# --- Rust: dependency cache with cargo-chef, then a static musl release binary ---------------
FROM ${RUST_IMAGE} AS rust-chef
# The image's toolchain is the pinned one; skip rust-toolchain.toml's editor components.
ENV RUSTUP_TOOLCHAIN=1.100.1 \
    CARGO_TERM_COLOR=never
# musl-dev ships with the image; cargo-chef caches dependency builds across source changes.
RUN cargo install cargo-chef --locked --version 0.1.78
WORKDIR /src

FROM rust-chef AS rust-planner
COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/
RUN cargo chef prepare --recipe-path recipe.json

FROM rust-chef AS rust-build
ENV SQLX_OFFLINE=true
COPY --from=rust-planner /src/recipe.json recipe.json
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    cargo chef cook --release --locked --target x86_64-unknown-linux-musl \
        --package api --recipe-path recipe.json
COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    cargo build --release --locked --target x86_64-unknown-linux-musl \
        --package api --bin tasklists

# --- Runtime: distroless static, non-root, binary and UI only ---------------------------------
FROM ${RUNTIME_IMAGE}
COPY --from=rust-build /src/target/x86_64-unknown-linux-musl/release/tasklists /app/tasklists
COPY --from=ui-build /src/ui/build /app/ui
USER nonroot:nonroot
EXPOSE 8080
ENTRYPOINT ["/app/tasklists"]
