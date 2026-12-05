# Lab 架構

## 網路分區

```
               你的主機 127.0.0.1
               │  (各服務只綁 loopback)
 ┌─────────────┴──────────────────────────────────────────┐
 │                     Docker host                        │
 │                                                        │
 │  lab-edge  172.30.0.0/24        lab-internal (internal) │
 │  ┌──────────────────────┐      ┌──────────────────────┐│
 │  │ vuln-web    :8080    │──────│ internal-app :9000   ││
 │  │ dvwa        :8081    │      │ internal-db  :3306   ││
 │  │ webgoat     :8082    │      │ registry     :5000   ││
 │  │ juice-shop  :3000    │      └──────────────────────┘│
 │  │ localstack  :4566    │                              │
 │  │ gitea       :3001    │      attacker 同時接兩網段     │
 │  └──────────────────────┘      （橫向移動的跳板）        │
 └────────────────────────────────────────────────────────┘
```

- `lab-edge`：對外（其實只對 127.0.0.1）入口，練 Web 攻擊。
- `lab-internal`：`internal: true`，沒有對外路由，練橫向移動。
- `attacker`：同時在兩個網段，當作攻擊者的立足點。

## 元件

| 元件 | 語言 / 映像 | 角色 |
|------|-------------|------|
| vuln-web | Rust (axum) | 自建脆弱應用，OWASP Top 10 |
| internal-app | Rust (axum) | 內網應用，SQLi / 資訊洩漏 |
| internal-db | MariaDB | 內網資料庫 |
| labkit | Rust (clap) | 自製攻擊 CLI |
| attacker | Kali | OSS 工具 + labkit |
| dvwa / juice / webgoat | 官方映像 | 額外練習靶機 |
| localstack | LocalStack | 雲端 IAM / S3 錯誤設定 |
| gitea | Gitea | CI/CD 與供應鏈情境 |

## 資料流（範例）

1. 打 `vuln-web /ping` 命令注入 → 反彈 shell 到 `attacker`。
2. 從 `attacker` 掃 `lab-internal` → 找到 `internal-app`。
3. `internal-app` SQLi → 拿 DB 憑證 → 連 `internal-db`。
4. `vuln-web /fetch` SSRF → 打 `localstack` / metadata。
