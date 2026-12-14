#![allow(dead_code, unused_imports, unused_variables)]

mod affinity;
mod db;
mod logger;
mod proxy;
mod thermal;
mod web;

use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::Semaphore;

const MAX_CONCURRENT: usize = 4;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    // 默认绑小核
    affinity::bind_small_cores();

    std::thread::spawn(thermal::thermal_loop);
    std::thread::spawn(logger::flush_loop);

    db::init()?;
    logger::log("iptv-proxy starting");

    // 初始化 sources.json
    if std::fs::read_to_string("/data/sources.json").is_err() {
        let _ = std::fs::write(
            "/data/sources.json",
            "[\"http://[2409:8087:5e09:24::4]:6610/PLTV/88888888/224/3221226150/index.m3u8\"]",
        );
    }

    let proxy_port: u16 = std::env::var("PROXY_PORT")
        .ok().and_then(|s| s.parse().ok()).unwrap_or(8880);

    // Web UI 线程
    tokio::spawn(web::serve());

    // 代理监听
    let listener = TcpListener::bind(("0.0.0.0", proxy_port)).await?;
    logger::log(format!("proxy listening on :{}", proxy_port));

    let sem = Arc::new(Semaphore::new(MAX_CONCURRENT));

    loop {
        let (client, peer) = listener.accept().await?;
        logger::log(format!("accept {}", peer));

        let sources = std::fs::read_to_string("/data/sources.json")
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
            .unwrap_or_default();

        if sources.is_empty() {
            logger::log("no sources");
            continue;
        }
        let src = sources[0].clone();
        let permit = sem.clone().acquire_owned().await?;

        tokio::spawn(async move {
            let _p = permit;
            let _ = proxy::handle_client(client, src).await;
        });
    }
}
