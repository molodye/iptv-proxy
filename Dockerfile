FROM arm64v8/rust:1.78-slim-bullseye AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libssl-dev libsqlite3-dev sqlite3 && \
    rm -rf /var/lib/apt/lists/*
COPY . .
RUN cargo build --release

FROM arm64v8/debian:bullseye-slim
ENV TZ=Asia/Shanghai
RUN ln -snf /usr/share/zoneinfo/$TZ /etc/localtime && echo $TZ > /etc/timezone
RUN apt-get update && apt-get install -y --no-install-recommends \
    sqlite3 ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/iptv-proxy /usr/local/bin/iptv-proxy
EXPOSE 8880 8765
CMD ["/usr/local/bin/iptv-proxy"]
