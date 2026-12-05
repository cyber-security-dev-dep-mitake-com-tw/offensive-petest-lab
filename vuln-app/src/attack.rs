//! 主動型弱點：SSRF 與 OS command injection。
use axum::{
    extract::Query,
    response::Html,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct UrlQ {
    url: Option<String>,
}

pub async fn fetch(Query(q): Query<UrlQ>) -> Html<String> {
    let url = q.url.unwrap_or_default();
    let mut content = String::new();
    if !url.is_empty() {
        // [VULN: A10] SSRF：使用者可控 URL，沒有 denylist / allowlist。
        // 可打內網服務、雲端 metadata (169.254.169.254)、localhost 管理介面。
        // 修法：白名單 scheme 與 host、解析後檢查每個 IP 是否為私有段。
        match reqwest::get(&url).await {
            Ok(resp) => match resp.text().await {
                Ok(t) => content = t.chars().take(4000).collect(),
                Err(e) => content = format!("error reading body: {e}"),
            },
            Err(e) => content = format!("error: {e}"),
        }
    }
    Html(format!(
        "<h2>Fetch</h2><form><input name='url' value='{url}' size='60'><button>Go</button></form>\
         <pre>{content}</pre>"
    ))
}

#[derive(Deserialize)]
pub struct PingQ {
    host: Option<String>,
}

pub async fn ping(Query(q): Query<PingQ>) -> Html<String> {
    let host = q.host.unwrap_or_else(|| "127.0.0.1".into());
    // [VULN: A03] OS command injection：sh -c 帶入使用者輸入。
    // 例：?host=127.0.0.1;id  或  ?host=$(cat /etc/passwd)
    // 修法：不用 shell，改用 Command::new("ping").arg("-c").arg("1").arg(host)，
    // 並驗證 host 只能是 IP / 合法主機名。
    let out = tokio::process::Command::new("sh")
        .arg("-c")
        .arg(format!("ping -c 1 {host}"))
        .output()
        .await;
    let text = match out {
        Ok(o) => format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        ),
        Err(e) => format!("error: {e}"),
    };
    Html(format!(
        "<h2>Ping {host}</h2><form><input name='host' value='{host}'><button>Ping</button></form>\
         <pre>{text}</pre>"
    ))
}
