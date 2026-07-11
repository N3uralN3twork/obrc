use std::env;
use std::hint::black_box;
use std::time::{Duration, Instant};

fn main() {
    let args = parse_args();

    println!(
        "Benchmarking in-process logic for {} iterations ({} warmup)",
        args.iterations,
        args.warmup
    );

    let start_time = Instant::now();

    // Warmup: cache code paths, JIT-like effects are not in Rust, but branch predictors and caches still settle.
    for _ in 0..args.warmup {
        run_logic_once();
    }

    let mut samples = Vec::with_capacity(args.iterations);
    for _ in 0..args.iterations {
        samples.push(run_logic_once());
    }

    samples.sort();

    let min = samples.first().copied().unwrap_or(Duration::ZERO);
    let max = samples.last().copied().unwrap_or(Duration::ZERO);
    let mean = mean_duration(&samples);
    let p50 = percentile(&samples, 0.50);
    let p95 = percentile(&samples, 0.95);
    let throughput = if mean.as_secs_f64() > 0.0 {
        1.0 / mean.as_secs_f64()
    } else {
        0.0
    };

    let elapsed_time = start_time.elapsed();

    println!("========================");
    println!("Completed {} timed runs", samples.len());
    println!("min   = {}", format_duration(min));
    println!("p50   = {}", format_duration(p50));
    println!("p95   = {}", format_duration(p95));
    println!("max   = {}", format_duration(max));
    println!("mean  = {}", format_duration(mean));
    println!("rps   = {:.2}", throughput);
    println!("time  = {}", format_duration(elapsed_time));
    println!("========================");
}

fn run_logic_once() -> Duration {
    let start = Instant::now();
    let out = obrc::primary_logic();
    let _ = black_box(out);
    start.elapsed()
}

fn mean_duration(samples: &[Duration]) -> Duration {
    if samples.is_empty() {
        return Duration::ZERO;
    }
    let total_nanos: u128 = samples.iter().map(|s| s.as_nanos()).sum();
    let mean_nanos = (total_nanos as f64) / (samples.len() as f64);
    Duration::from_nanos(mean_nanos as u64)
}

fn percentile(samples: &[Duration], quantile: f64) -> Duration {
    if samples.is_empty() {
        return Duration::ZERO;
    }
    let idx = (((samples.len() - 1) as f64) * quantile).round() as usize;
    samples[idx]
}

fn format_duration(d: Duration) -> String {
    let nanos = d.as_nanos() as f64;
    if nanos < 1_000.0 {
        format!("{:.2} ns", nanos)
    } else if nanos < 1_000_000.0 {
        format!("{:.2} us", nanos / 1_000.0)
    } else if nanos < 1_000_000_000.0 {
        format!("{:.2} ms", nanos / 1_000_000.0)
    } else {
        format!("{:.3} s", nanos / 1_000_000_000.0)
    }
}

fn parse_args() -> Args {
    let cli = env::args().skip(1).collect::<Vec<_>>();
    let mut iterations = 100usize;
    let mut warmup = 10usize;

    let mut i = 0usize;
    while i < cli.len() {
        match cli[i].as_str() {
            "-h" | "--help" => {
                print_help();
                std::process::exit(0);
            }
            "--iterations" | "-n" => {
                let value = cli.get(i + 1).expect("missing --iterations value");
                iterations = value.parse().expect("invalid --iterations value");
                i += 1;
            }
            "--warmup" | "-w" => {
                let value = cli.get(i + 1).expect("missing --warmup value");
                warmup = value.parse().expect("invalid --warmup value");
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }

    Args {
        iterations,
        warmup,
    }
}

struct Args {
    iterations: usize,
    warmup: usize,
}

fn print_help() {
    println!("Usage:");
    println!("  cargo run --bin bench_logic -- [options]");
    println!();
    println!("Options:");
    println!("  -n, --iterations <n>    Number of measured iterations (default: 100)");
    println!("  -w, --warmup <n>        Warmup iterations before timing (default: 10)");
    println!("  -h, --help              Show this help text");
}

