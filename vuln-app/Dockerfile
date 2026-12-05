# ---- build stage ----
FROM rust:latest AS build
WORKDIR /app
COPY Cargo.toml ./
# 先放一個空 main 以快取相依編譯
RUN mkdir src && echo 'fn main(){}' > src/main.rs && cargo build --release && rm -rf src
COPY src ./src
RUN touch src/main.rs && cargo build --release

# ---- runtime stage ----
FROM debian:trixie-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends iputils-ping ca-certificates \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /app/target/release/vuln-web /usr/local/bin/vuln-web
RUN mkdir -p /data/uploads /data/files /flag \
 && echo "welcome to vuln-web" > /data/files/welcome.txt \
 && echo "FLAG{you_are_admin_via_cookie_forgery}" > /flag/admin.txt
EXPOSE 5000
CMD ["vuln-web"]
