use crate::{affinity, db, logger};
use bytes::Bytes;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const BUF_SIZE: usize = 256 * 1024;
const TIMEOUT_SECS: u64 = 5;

pub async fn handle_client(mut client: TcpStream, source: String) -> anyhow::Result<()> {
    logger::log(format!("TVBox connected -> {}", source));
    db::record(&source, "started");

    let result = proxy_stream(&mut client, &source).await;

    match &result {
        Ok(_) => db::record(&source, "stopped"),
        Err(e) => {
            db::record(&source, &format!("failed: {}", e));
            logger::log(format!("proxy error: {}", e));
        }
    }
    result
}

fn parse_url(url: &str) -> anyhow::Result<(String, u16, String)> {
    let rest = url.strip_prefix("http://").unwrap_or(url);
    let (host_port, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    // IPv6 形如 [2409:...]:6610
    let (host, port) = if host_port.starts_with('[') {
        let end = host_port.find(']').ok_or_else(|| anyhow::anyhow!("bad ipv6"))?;
        let host = &host_port[1..end];
        let port = if host_port[end + 1..].starts_with(':') {
            host_port[end + 2..].parse::<u16>()?
        } else { 80 };
        (host.to_string(), port)
    } else {
        match host_port.rfind(':') {
            Some(i) => (host_port[..i].to_string(), host_port[i + 1..].parse::<u16>()?),
            None => (host_port.to_string(), 80),
        }
    };
    Ok((host, port, path.to_string()))
}

async fn proxy_stream(client: &mut TcpStream, source: &str) -> anyhow::Result<()> {
    let (host, port, path) = parse_url(source)?;
    let addr = format!("{}:{}", host, port);

    let mut server = TcpStream::connect(&addr).await?;
    server.set_nodelay(true).ok();

    let rnd: u32 = rand::random();
    let req = format!(
        "GET {}?_t={}&rnd={} HTTP/1.1\r\n\
         Host: {}\r\n\
         User-Agent: Mozilla/5.0\r\n\
         Accept: */*\r\n\
         Connection: keep-alive\r\n\r\n",
        path, chrono::Utc::now().timestamp(), rnd, host
    );
    server.write_all(req.as_bytes()).await?;

    let mut buf = vec![0u8; BUF_SIZE];
    let mut last = Instant::now();
    let mut total: u64 = 0;

    loop {
        match tokio::time::timeout(Duration::from_secs(TIMEOUT_SECS), server.read(&mut buf)).await {
            Ok(Ok(0)) => break,
            Ok(Ok(n)) => {
                client.write_all(&buf[..n]).await?;
                total += n as u64;
                last = Instant::now();
                // 如果吞吐偏低，短暂升大核（1 秒）再回小核
                if n < 16 * 1024 && last.elapsed() < Duration::from_millis(50) {
                    affinity::bind_big_cores();
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    affinity::bind_small_cores();
                }
                let _ = Bytes::copy_from_slice(&buf[..0]); // 保持零拷贝思路占位
            }
            Ok(Err(e)) => return Err(e.into()),
            Err(_) => anyhow::bail!("stream timeout"),
        }
        if total % (10 * 1024 * 1024) < n as u64 {
            logger::log(format!("transferred {} MB", total / 1024 / 1024));
        }
    }
    Ok(())
}
