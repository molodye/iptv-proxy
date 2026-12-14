use std::fs::OpenOptions;
use std::io::Write;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

static LOG_BUF: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn log(msg: impl Into<String>) {
    let s = format!("[{}] {}", chrono::Local::now().format("%F %T"), msg.into());
    println!("{}", s);
    LOG_BUF.lock().unwrap().push(s);
}

pub fn flush_loop() {
    loop {
        thread::sleep(Duration::from_secs(300));
        let logs = {
            let mut buf = LOG_BUF.lock().unwrap();
            if buf.is_empty() { continue; }
            std::mem::take(&mut *buf)
        };
        if let Ok(mut f) = OpenOptions::new()
            .create(true).append(true).open("/data/proxy.log")
        {
            for l in logs { let _ = writeln!(f, "{}", l); }
        }
    }
}
