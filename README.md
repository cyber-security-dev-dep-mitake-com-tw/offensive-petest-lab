# offensive-lab

一套自包含的滲透測試練習環境。用 Docker Compose 在本機起一整組**故意有漏洞**的靶機、一個自建的脆弱 Web 應用（Rust / axum）、攻擊者工具容器，以及對應的 playbook、工具腳本與弱點報告範本。

> ⚠️ **只在本機 / 隔離網路使用。** 所有服務都有真實漏洞，且刻意不做硬化。不要把 `docker-compose.yml` 部署到對外網段，也不要在公司網路或正式環境跑。預設只綁 `127.0.0.1`。

## 這個 lab 練什麼

| 領域 | 靶機 / 內容 | 位置 |
|------|-------------|------|
| Web 應用漏洞 | DVWA、Juice Shop、WebGoat、自建 `vuln-web`（OWASP Top 10） | `targets/`, `vuln-app/` |
| 網路 / AD 滲透 | 內網 Web 服務、SSH、SMB 模擬、可橫向移動的多節點網段 | `targets/`, `network/` |
| 雲端 / 容器逃逸 | Docker socket 暴露、K8s 錯誤 RBAC、雲端 IAM 錯誤設定（LocalStack） | `cloud/` |
| CI/CD 與供應鏈 | 惡意依賴、Pipeline token 洩漏、SSRF 打到內部 metadata | `cicd/` |
| 工具腳本集 | recon / 掃描 / exploit 範例腳本 | `tools/` |
| 演練手冊 | 每個情境的逐步 walkthrough | `playbooks/` |
| 報告範本 | 弱點報告、復現步驟、修補建議 | `reports/` |

## 快速開始

需求：Docker 29+、Docker Compose v2+、約 12 GB RAM。

```bash
cp .env.example .env          # 可調 port 與密碼
docker compose up -d --build  # 第一次 build 較久
docker compose ps
```

起好後：

| 服務 | URL / 連線 | 用途 |
|------|-----------|------|
| vuln-web | http://127.0.0.1:8080 | 自建脆弱應用 |
| dvwa | http://127.0.0.1:8081 | DVWA |
| juice-shop | http://127.0.0.1:3000 | OWASP Juice Shop |
| webgoat | http://127.0.0.1:8082/WebGoat | WebGoat |
| internal-app | http://127.0.0.1:9000 | 內網橫向移動起點 |
| localstack | http://127.0.0.1:4566 | 雲端 IAM 錯誤設定 |
| gitea | http://127.0.0.1:3001 | CI/CD 供應鏈情境 |
| attacker | `docker compose exec attacker bash` | Kali-like 工具容器 |

## 結束

驗證各情境是否正常：

```bash
./verify.sh
```

清理環境：

```bash
docker compose down -v        # 連同 volume 一起清掉
```

## 目錄

```
offensive-lab/
├── docker-compose.yml        # 主要編排
├── .env.example
├── Makefile                  # up / down / attacker / check
├── FLAGS.md                  # flag 索引
├── vuln-app/                 # 自建脆弱 Web 應用（Rust / axum）
├── targets/                  # 各靶機的 compose override / 設定
├── network/                  # 內網與 AD 模擬節點（internal-app / db）
├── cloud/                    # 雲端 / 容器逃逸情境（localstack init）
├── cicd/                     # CI/CD 與供應鏈情境（Gitea sample repo）
├── tools/                    # 攻擊工具
│   ├── attacker/             # Kali 容器
│   ├── labkit/               # 自製 Rust 攻擊 CLI
│   ├── cheatsheets/          # bash / powershell / cmd
│   └── wordlists/
├── playbooks/                # 演練手冊
└── reports/                  # 報告範本
```

## 指令速查

完整教學手冊見 [docs/manual.md](docs/manual.md)。架構圖見 [docs/architecture.md](docs/architecture.md)。

攻擊指令（bash / PowerShell / cmd）、反向 shell 與提權技巧見
[tools/cheatsheets](tools/cheatsheets/)。自製 Rust 工具 `labkit` 的用法見
[tools/README.md](tools/README.md)。

## 授權與範圍

本專案僅供授權範圍內的教學與自我訓練。你只能對自己擁有或明確被授權的系統使用這些技巧。每個 playbook 開頭都標示了預期授權範圍。
