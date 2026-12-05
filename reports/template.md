# 弱點報告範本

## 基本資料

| 欄位 | 內容 |
|------|------|
| 報告編號 | LAB-YYYY-NNN |
| 受測目標 | |
| 測試時間 | |
| 測試人員 | |
| 授權範圍 | |

## 摘要

| 嚴重度 | 數量 |
|--------|------|
| Critical | |
| High | |
| Medium | |
| Low | |

## 弱點清單

| # | 名稱 | 嚴重度 | 位置 | 狀態 |
|---|------|--------|------|------|
| 1 | | | | 未修復 |

---

## 弱點 1：<名稱>

**嚴重度**：High（CVSS: 3.1 / AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:N = 9.1）
**OWASP 類別**：A03 Injection
**位置**：`GET /search?q=`

### 描述

簡述弱點與影響。

### 復現步驟

1. 進入 `http://127.0.0.1:8080/search`
2. 送出 payload：

```bash
curl -s "http://127.0.0.1:8080/search?q=' UNION SELECT id,username,0,password_hash FROM users-- -"
```

3. 觀察回應包含所有使用者的 password hash。

### 證明（PoC）

```
（貼上請求 / 回應、截圖、dump）
```

### 影響

可取得所有帳號密碼雜湊，進一步登入或橫向移動。

### 根因

`search` handler 用 `format!` 將 `q` 拼進 SQL。

### 修補建議

使用參數化查詢：

```rust
conn.prepare("SELECT id,name,price,description FROM products WHERE name LIKE ?1")?
    .query_map([format!("%{q}%")], ...)?;
```

並加上輸入驗證與 WAF 作為縱深防禦。

### 參考

- OWASP Top 10 2021 A03
- CWE-89

---

## 附錄

- 工具清單與版本
- 測試範圍示意圖
- 原始 log
