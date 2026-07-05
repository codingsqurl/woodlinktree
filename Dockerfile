# Multi-stage build: everything (template, CSS, images, fonts) is embedded in
# the binary, so the runtime stage needs nothing but the executable.
FROM rust:1.95-slim AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY templates ./templates
COPY assets ./assets
RUN cargo build --release

FROM debian:bookworm-slim
RUN useradd --system --no-create-home app
COPY --from=build /app/target/release/woodlinktree /usr/local/bin/woodlinktree
USER app
ENV PORT=8080
EXPOSE 8080
CMD ["woodlinktree"]
