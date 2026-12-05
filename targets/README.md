# targets/

額外靶機。主 `docker-compose.yml` 已含 DVWA、Juice Shop、WebGoat、vuln-web；這裡是 Wordpress 與 Metasploitable2 的 override。

## 啟動額外靶機

在 repo 根目錄：

```bash
docker compose -f docker-compose.yml -f targets/docker-compose.extra.yml up -d
```

只起其中一個：

```bash
docker compose -f docker-compose.yml -f targets/docker-compose.extra.yml up -d wordpress
docker compose -f docker-compose.yml -f targets/docker-compose.extra.yml up -d metasploitable
```

| 靶機 | 位址 | 說明 |
|------|------|------|
| WordPress | http://127.0.0.1:8083 | 自動安裝完成：`admin` / `password`，另有 `student` / `student123` |
| Metasploitable2 | http://127.0.0.1:8020 | 經典滿漏洞靶機（FTP/SSH/Telnet/MySQL…） |

WordPress 由 `wp-cli` 一次性容器自動安裝（帳號見上表）。若要重裝：

```bash
docker compose -f docker-compose.yml -f targets/docker-compose.extra.yml run --rm wp-cli
```

> Metasploitable 的其他服務沒有 publish，請從 attacker 容器用 `metasploitable` 這個 hostname 打：
> `docker compose exec attacker nmap -sV metasploitable`

## 自行新增靶機

在自己的 override 檔加入 service，`networks: [lab-edge]`，port 綁 `127.0.0.1`。
