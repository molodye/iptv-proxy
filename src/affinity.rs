use libc::{cpu_set_t, sched_setaffinity, CPU_SET, CPU_ZERO};
use std::mem::zeroed;

/// 默认绑小核 CPU0-3，降低温度
pub fn bind_small_cores() {
    unsafe {
        let mut set: cpu_set_t = zeroed();
        CPU_ZERO(&mut set);
        for cpu in 0..4 {
            CPU_SET(cpu, &mut set);
        }
        if sched_setaffinity(0, std::mem::size_of::<cpu_set_t>(), &set) == -1 {
            eprintln!("bind small cores failed");
        } else {
            println!("bound to small cores 0-3");
        }
    }
}

/// 需要时临时绑大核 CPU4-5
pub fn bind_big_cores() {
    unsafe {
        let mut set: cpu_set_t = zeroed();
        CPU_ZERO(&mut set);
        CPU_SET(4, &mut set);
        CPU_SET(5, &mut set);
        if sched_setaffinity(0, std::mem::size_of::<cpu_set_t>(), &set) == -1 {
            eprintln!("bind big cores failed");
        } else {
            println!("bound to big cores 4-5");
        }
    }
}
