# 攻擊者容器：Kali（OSS 工具集）+ 自製 Rust labkit
#
# 建置 context 是 ./tools（見 docker-compose.yml），所以可拿到 labkit/ 與 cheatsheets/。

# ---- stage 1: 編譯 Rust labkit ----
FROM rust:latest AS labkit-build
WORKDIR /build
COPY labkit/Cargo.toml ./
RUN mkdir src && echo 'fn main(){}' > src/main.rs \
 && cargo build --release && rm -rf src
COPY labkit/src ./src
RUN touch src/main.rs && cargo build --release

# ---- stage 2: Kali + 工具 ----
FROM kalilinux/kali-rolling

ENV DEBIAN_FRONTEND=noninteractive TERM=xterm-256color

RUN apt-get update && apt-get install -y --no-install-recommends \
      nmap masscan ffuf gobuster dirb feroxbuster \
      sqlmap nikto wapiti whatweb \
      hydra john hashcat \
      netcat-openbsd socat rlwrap \
      curl wget jq git vim less procps \
      python3 python3-pip \
      dnsutils whois smbclient enum4linux \
      mariadb-client ldap-utils awscli \
      metasploit-framework impacket-scripts wpscan \
      iputils-ping net-tools \
 && rm -rf /var/lib/apt/lists/*

# 選用（較重，需要的話自行取消註解）：
#   RUN apt-get update && apt-get install -y wpscan \
#    && rm -rf /var/lib/apt/lists/*

COPY --from=labkit-build /build/target/release/labkit /usr/local/bin/labkit
COPY cheatsheets /tools/cheatsheets
COPY wordlists /tools/wordlists

WORKDIR /tools
CMD ["sleep", "infinity"]
