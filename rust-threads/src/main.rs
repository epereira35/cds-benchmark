use std::thread;
use std::sync::{Arc};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;
use libc::{getrusage, rusage, RUSAGE_SELF};

const MAX_NUM: u64 = 100_000_000;

fn is_prime(n: u64) -> bool {
    if n < 2 { return false; }
    if n == 2 { return true; }
    if n % 2 == 0 { return false; }
    let mut i = 3;
    while i * i <= n {
        if n % i == 0 { return false; }
        i += 2;
    }
    true
}

fn get_cpu_time() -> f64 {
    unsafe {
        let mut usage: rusage = std::mem::zeroed();
        getrusage(RUSAGE_SELF, &mut usage);
        let user = usage.ru_utime.tv_sec as f64 + usage.ru_utime.tv_usec as f64 / 1e6;
        let sys = usage.ru_stime.tv_sec as f64 + usage.ru_stime.tv_usec as f64 / 1e6;
        user + sys
    }
}

fn main() {
    let num_threads = num_cpus::get(); 
    let prime_count = Arc::new(AtomicU64::new(0));
    let chunk = MAX_NUM / num_threads as u64;

    let cpu_start = get_cpu_time();
    let wall_start = Instant::now();

    let mut handles = Vec::with_capacity(num_threads);

    for i in 0..num_threads {
        let start = i as u64 * chunk + 1;
        let end = if i == num_threads - 1 { MAX_NUM } else { start + chunk - 1 };
        let pc_ref = Arc::clone(&prime_count);  

        handles.push(thread::spawn(move || {
            for n in start..=end {
                if is_prime(n) {
                    pc_ref.fetch_add(1, Ordering::Relaxed);
                }
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    let wall_time = wall_start.elapsed();
    let cpu_end = get_cpu_time();

    let mem_kb = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|line| line.starts_with("VmRSS:"))
                .and_then(|line| {
                    line.split_whitespace().nth(1).and_then(|v| v.parse::<u64>().ok())
                })
        }).unwrap_or(0);

    println!("Primes found: {}", prime_count.load(Ordering::Relaxed));
    println!("Execution time: {:.3} seconds", wall_time.as_secs_f64());
    println!("CPU time: {:.3} seconds", cpu_end - cpu_start);
    println!("Peak memory usage: {} KB ({} MB)", mem_kb, mem_kb / 1024);
}
