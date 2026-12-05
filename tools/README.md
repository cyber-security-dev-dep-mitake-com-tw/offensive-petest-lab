# tools/

攻擊者容器與輔助工具。

```
tools/
├── attacker/Dockerfile    # Kali + OSS 工具 + labkit
├── labkit/                # 自製 Rust 攻擊輔助 CLI
├── cheatsheets/           # bash / powershell / cmd 指令速查
└── wordlists/             # 自訂字典
```

## 進入攻擊者容器

```bash
docker compose exec attacker bash
# 或從主機
docker compose run --rm attacker bash
```

## 容器內已安裝的 OSS 工具（節錄）

| 類別 | 工具 |
|------|------|
| 掃描 | nmap, masscan, ffuf, gobuster, dirb, feroxbuster |
| Web | sqlmap, nikto, wapiti, whatweb, wpscan |
| 密碼 | hydra, john, hashcat |
| 網路 | netcat, socat, smbclient, enum4linux, dnsutils, mariadb-client |
| AD | impacket（`impacket-*`）, ldap-utils |
| 框架 | metasploit-framework |
| 雲端 | awscli |
| 其他 | curl, jq, python3, rlwrap |

需要更重的工具（Metasploit、impacket、wpscan）可取消 `attacker/Dockerfile` 裡的註解重新 build。

## labkit（Rust）

```bash
labkit recon http://127.0.0.1:8080
labkit sqli  http://127.0.0.1:8080/search q
labkit xss   http://127.0.0.1:8080/greet name
labkit ssrf  http://127.0.0.1:8080/fetch url http://internal-app:9000/debug
labkit cmdi  http://127.0.0.1:8080/ping host id
labkit idor  'http://127.0.0.1:8080/note/{id}' 1 5
```

## 指令速查

- [bash.md](cheatsheets/bash.md)
- [powershell.md](cheatsheets/powershell.md)
- [cmd.md](cheatsheets/cmd.md)
