use crate::db;
use axum::{
    extract::Path,
    http::StatusCode,
    response::{Html, IntoResponse, Redirect},
    routing::{get, post},
    Form, Json, Router,
};
use serde::Deserialize;
use std::fs;
use tower_http::trace::TraceLayer;

const SOURCES: &str = "/data/sources.json";

#[derive(Deserialize)]
struct AddForm { url: String }

fn load_sources() -> Vec<String> {
    fs::read_to_string(SOURCES)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_sources(s: &[String]) {
    let _ = fs::write(SOURCES, serde_json::to_string_pretty(s).unwrap_or_default());
}

async fn index() -> Html<String> {
    let sources = load_sources();
    let history = db::list_history();

    let mut src_html = String::new();
    for (i, s) in sources.iter().enumerate() {
        src_html.push_str(&format!(
            "<li><span>{}</span><form method='post' action='/delete/{}'><button>删除</button></form></li>",
            s, i
        ));
    }
    if src_html.is_empty() { src_html.push_str("<li>暂无直播源</li>"); }

    let mut his_html = String::new();
    for h in history {
        his_html.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            h.id, h.url, h.status, h.timestamp
        ));
    }
    if his_html.is_empty() {
        his_html.push_str("<tr><td colspan=4>无记录</td></tr>");
    }

    Html(format!(
        r#"<!DOCTYPE html><html><head><meta charset="utf-8"><title>IPTV 代理</title>
        <style>
        body{{font-family:sans-serif;margin:24px;max-width:1100px;margin:auto}}
        .box{{background:#f5f6f7;padding:16px;border-radius:8px;margin:16px 0}}
        table{{width:100%;border-collapse:collapse}} td,th{{border:1px solid #ccc;padding:6px}}
        button{{padding:4px 10px;background:#0d6efd;color:#fff;border:none;border-radius:4px}}
        input{{padding:6px;width:70%}}
        </style></head><body>
        <h1>IPTV 代理服务</h1>
        <div class="box"><h2>添加直播源</h2>
          <form method='post' action='/add'>
            <input name='url' placeholder='IPv6 直播源 URL' required>
            <button>添加</button>
          </form>
        </div>
        <div class="box"><h2>当前直播源</h2><ul>{}</ul></div>
        <div class="box"><h2>使用记录</h2>
          <table><tr><th>ID</th><th>URL</th><th>状态</th><th>时间</th></tr>{}</table>
        </div></body></html>"#,
        src_html, his_html
    ))
}

async fn add(Form(f): Form<AddForm>) -> impl IntoResponse {
    if !f.url.is_empty() {
        let mut s = load_sources();
        if !s.contains(&f.url) { s.push(f.url); save_sources(&s); }
    }
    Redirect::to("/")
}

async fn delete(Path(i): Path<usize>) -> impl IntoResponse {
    let mut s = load_sources();
    if i < s.len() { s.remove(i); save_sources(&s); }
    Redirect::to("/")
}

async fn stats() -> Json<Vec<db::HistoryItem>> {
    Json(db::list_history())
}

pub fn router() -> Router {
    Router::new()
        .route("/", get(index))
        .route("/add", post(add))
        .route("/delete/:i", post(delete))
        .route("/get_usage_stats", get(stats))
        .layer(TraceLayer::new_for_http())
}

pub async fn serve() {
    let port: u16 = std::env::var("WEB_PORT").ok().and_then(|s| s.parse().ok()).unwrap_or(8765);
    let app = router();
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await.unwrap();
    tracing::info!("web ui on :{}", port);
    axum::serve(listener, app).await.unwrap();
}

#[allow(dead_code)]
fn _unused(_: StatusCode) {}
