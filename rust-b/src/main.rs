use std::env;
use std::time::Instant;
use std::fs::File;
use std::io::{BufRead, BufReader};
use libc::{getrusage, rusage, RUSAGE_SELF};

#[macro_use]
extern crate lazy_static;

#[derive(Debug, Clone)]
struct Body {
    x: f64,
    y: f64,
    z: f64,
    vx: f64,
    vy: f64,
    vz: f64,
    mass: f64,
    fx: f64,
    fy: f64,
    fz: f64,
}

impl Body {
    fn new(x: f64, y: f64, z: f64, vx: f64, vy: f64, vz: f64, mass: f64) -> Self {
        Body {
            x,
            y,
            z,
            vx,
            vy,
            vz,
            mass,
            fx: 0.0,
            fy: 0.0,
            fz: 0.0,
        }
    }

    fn reset_forces(&mut self) {
        self.fx = 0.0;
        self.fy = 0.0;
        self.fz = 0.0;
    }

    fn update_velocity(&mut self, dt: f64) {
        self.vx += (self.fx / self.mass) * dt;
        self.vy += (self.fy / self.mass) * dt;
        self.vz += (self.fz / self.mass) * dt;
    }

    fn update_position(&mut self, dt: f64) {
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        self.z += self.vz * dt;
    }
}

const PI: f64 = 3.14159265358979323;
const SOLAR_MASS: f64 = 4.0 * PI * PI;
const DAYS_PER_YEAR: f64 = 365.24;
const G: f64 = 6.674e-11;

// Global body objects
lazy_static::lazy_static! {
    static ref SUN: Body = Body::new(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, SOLAR_MASS);
    static ref JUPITER: Body = Body::new(
        4.84143144246472090e+00,
        -1.16032004402742839e+00,
        -1.03622044471123109e-01,
        1.66007664274403694e-03 * DAYS_PER_YEAR,
        7.69901118419740425e-03 * DAYS_PER_YEAR,
        -6.90460016972063023e-05 * DAYS_PER_YEAR,
        9.54791938424326609e-04 * SOLAR_MASS,
    );
    static ref SATURN: Body = Body::new(
        8.34336671824457987e+00,
        4.12479856412430479e+00,
        -4.03523417114321381e-01,
        -2.76742510726862411e-03 * DAYS_PER_YEAR,
        4.99852801234917238e-03 * DAYS_PER_YEAR,
        2.30417297573763929e-05 * DAYS_PER_YEAR,
        2.85885980666130812e-04 * SOLAR_MASS,
    );
    static ref URANUS: Body = Body::new(
        1.28943695621391310e+01,
        -1.51111514016986312e+01,
        -2.23307578892655734e-01,
        2.96460137564761618e-03 * DAYS_PER_YEAR,
        2.37847173959480950e-03 * DAYS_PER_YEAR,
        -2.96589568540237556e-05 * DAYS_PER_YEAR,
        4.36624404335156298e-05 * SOLAR_MASS,
    );
    static ref NEPTUNE: Body = Body::new(
        1.53796971148509165e+01,
        -2.59193146099879641e+01,
        1.79258772950371181e-01,
        2.68067772490389322e-03 * DAYS_PER_YEAR,
        1.62824170038242295e-03 * DAYS_PER_YEAR,
        -9.51592254519715870e-05 * DAYS_PER_YEAR,
        5.15138902046611451e-05 * SOLAR_MASS,
    );
}

fn read_memory_kb() -> Option<u64> {
    let file = File::open("/proc/self/status").ok()?;
    let reader = BufReader::new(file);
    for line in reader.lines() {
        if let Ok(line) = line {
            if line.starts_with("VmRSS:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    return parts[1].parse::<u64>().ok();
                }
            }
        }
    }
    None
}

fn get_cpu_time() -> std::time::Duration {
    unsafe {
        let mut usage: rusage = std::mem::zeroed();
        getrusage(RUSAGE_SELF, &mut usage);
        let user = std::time::Duration::new(
            usage.ru_utime.tv_sec as u64,
            (usage.ru_utime.tv_usec * 1000) as u32,
        );
        let sys = std::time::Duration::new(
            usage.ru_stime.tv_sec as u64,
            (usage.ru_stime.tv_usec * 1000) as u32,
        );
        user + sys
    }
}

fn simulate(bodies: &mut Vec<Body>, steps: i32, dt: f64) {
    for _step in 0..steps {
        for body in bodies.iter_mut() {
            body.reset_forces();
        }
        let n = bodies.len();
        for i in 0..n {
            for j in (i + 1)..n {
                let dx = bodies[i].x - bodies[j].x;
                let dy = bodies[i].y - bodies[j].y;
                let dz = bodies[i].z - bodies[j].z;
                let distance = (dx * dx + dy * dy + dz * dz).sqrt();
                let force_magnitude = G * bodies[i].mass * bodies[j].mass / (distance * distance);
                let fx = force_magnitude * dx / distance;
                let fy = force_magnitude * dy / distance;
                let fz = force_magnitude * dz / distance;
                bodies[i].fx -= fx;
                bodies[i].fy -= fy;
                bodies[i].fz -= fz;
                bodies[j].fx += fx;
                bodies[j].fy += fy;
                bodies[j].fz += fz;
            }
        }
        for body in bodies.iter_mut() {
            body.update_velocity(dt);
            body.update_position(dt);
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <number_of_steps>", args[0]);
        std::process::exit(1);
    }
    let n: i32 = args[1].parse().expect("Please provide a valid number");
    let dt = 0.1;
    let mut bodies = vec![SUN.clone(), JUPITER.clone(), SATURN.clone(), URANUS.clone(), NEPTUNE.clone()];

    let mem_before = read_memory_kb().unwrap_or(0);
    let cpu_before = get_cpu_time();
    let start = Instant::now();

    simulate(&mut bodies, n, dt);

    let duration = start.elapsed();
    let cpu_after = get_cpu_time();
    let mem_after = read_memory_kb().unwrap_or(0);

    let peak_mem = std::cmp::max(mem_before, mem_after);

    println!("Wall-clock time: {:.3} seconds", duration.as_secs_f64());
    println!("CPU time (user + sys): {:.3} seconds", (cpu_after - cpu_before).as_secs_f64());
    println!("Peak memory usage (VmRSS): {} KB ({} MB)", peak_mem, peak_mem / 1024);
}
