# Flag 索引

每個情境藏一個 flag，用來確認你真的打通了。全部都是本 lab 自造，不是真實憑證。

| Flag | 位置 / 取得方式 | Playbook |
|------|----------------|----------|
| `FLAG{id_the_data_leak_is_easy}` | vuln-web `/note/2`（IDOR） | 01 |
| `FLAG{you_are_admin_via_cookie_forgery}` | vuln-web `/admin`（偽造 `session_role=admin` cookie） | 01 |
| `FLAG{internal_admin_panel}` | internal-app `/admin`（SQLi 登入繞過） | 03 |
| `FLAG{internal_db_pwned}` | internal-db `employees.secret`（admin） | 03 |
| `FLAG{s3_public_bucket_leak}` | localstack S3 `company-backups/db/secret.txt` | 04 |
| `FLAG{secrets_manager_pwned}` | localstack Secrets Manager `prod/db` | 04 |

> 命令注入與路徑穿越可讀到 `/flag/admin.txt`（vuln-web 容器內），那是同一個 admin flag 的另一個入口。
