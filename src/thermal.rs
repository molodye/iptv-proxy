use std::fs;
use std::thread;
use std::time::Duration;

const TEMP_HOT: i32 = 75_000;
const TEMP_COOL: i32 = 65_000;

fn read_temp() -> Option<i32> {
    fs::read_to_string("/sys/class/thermal/thermal_zone0/temp")
        .ok()
        .and_then(|s| s.trim().parse().ok())
}

fn set_max_freq(policy: &str, freq: u64) {
    let path = format!("/sys/devices/system/cpu/cpufreq/{}/scaling_max_freq", policy);
    let _ = fs::write(path, freq.to_string());
}

pub fn thermal_loop() {
    let mut throttled = false;
    loop {
        if let Some(temp) = read_temp() {
            if temp > TEMP_HOT && !throttled {
                set_max_freq("policy4", 1_416_000);
                set_max_freq("policy5", 1_416_000);
                throttled = true;
                tracing::warn!("thermal throttle on: {} mC", temp);
            } else if temp < TEMP_COOL && throttled {
                set_max_freq("policy4", 1_800_000);
                set_max_freq("policy5", 1_800_000);
                throttled = false;
                tracing::info!("thermal throttle off: {} mC", temp);
            }
        }
        thread::sleep(Duration::from_secs(5));
    }
}
