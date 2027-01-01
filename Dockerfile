FROM rust:1-slim-trixie AS build
RUN apt-get update && apt-get install -y --no-install-recommends build-essential pkg-config libssl-dev ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src/ src/
COPY api/ api/
COPY public/ public/
RUN cargo build --release --locked --no-default-features --bin github-stats -j 2

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3t64 && rm -rf /var/lib/apt/lists/* && mkdir /data && chown 10001:10001 /data
COPY --from=build /src/target/release/github-stats /usr/local/bin/github-stats
ENV STATS_DATA_DIR=/data PORT=3000
EXPOSE 3000
USER 10001:10001
CMD ["github-stats"]
