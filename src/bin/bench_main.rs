use std::env;
use std::path::{Path};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

struct Args {
    command: String,
    args: Vec<String>,
    iterations: usize,
    warmup: usize,
}

fn main() {
    let args = parse_args();

    let command = Path::new(&args.command).to_path_buf();
    if !command.exists() {
        eprintln!("Error: command not found: {}", command.display());
        std::process::exit(1);
    }

    println!(
        "Benchmarking {} for {} iterations ({} warmup)",
        command.display(),
        args.iterations,
        args.warmup
    );
    if !args.args.is_empty() {
        println!("Passing args: {:?}", args.args);
    }

    for _ in 0..args.warmup {
        run_once(&command, &args.args, false);
    }

    let mut samples = Vec::with_capacity(args.iterations);
    for _ in 0..args.iterations {
        samples.push(run_once(&command, &args.args, false));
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

    println!();
    println!("Completed {} timed runs", samples.len());
    println!("min   = {}", format_duration(min));
    println!("p50   = {}", format_duration(p50));
    println!("p95   = {}", format_duration(p95));
    println!("max   = {}", format_duration(max));
    println!("mean  = {}", format_duration(mean));
    println!("rps   = {:.2}", throughput);
}

fn run_once(command: &Path, args: &[String], capture_output: bool) -> Duration {
    let mut cmd = Command::new(command);
    cmd.args(args);

    if capture_output {
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    } else {
        cmd.stdout(Stdio::null()).stderr(Stdio::null());
    }

    let start = Instant::now();
    let status = cmd
        .status()
        .expect("failed to run target command");
    let elapsed = start.elapsed();

    if !status.success() {
        eprintln!("Warning: command exited with non-zero status: {:?}", status.code());
    }

    elapsed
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
        format!("{:.2} µs", nanos / 1_000.0)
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
    let mut command: Option<String> = None;
    let mut program_args: Vec<String> = Vec::new();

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
            "--command" | "-c" => {
                command = Some(
                    cli.get(i + 1)
                        .expect("missing --command value")
                        .to_string(),
                );
                i += 1;
            }
            "--" => {
                program_args.extend(cli[i + 1..].iter().cloned());
                break;
            }
            token => {
                if command.is_none() {
                    command = Some(token.to_string());
                } else {
                    program_args.push(token.to_string());
                }
            }
        }
        i += 1;
    }

    let mut command = command.unwrap_or_else(|| default_binary_path());
    if !command.ends_with(std::env::consts::EXE_EXTENSION) && cfg!(windows) {
        command.push('.');
        command.push_str(std::env::consts::EXE_EXTENSION);
    }
    Args {
        command,
        args: program_args,
        iterations,
        warmup,
    }
}

fn default_binary_path() -> String {
    if cfg!(windows) {
        String::from("target\\debug\\obrc.exe")
    } else {
        String::from("target/debug/obrc")
    }
}

fn print_help() {
    println!("This binary benchmarks end-to-end process startup + execution.");
    println!("Usage:");
    println!("  cargo run --bin bench_main -- [options] [--command <path>] [-- <program args>]");
    println!();
    println!("Options:");
    println!("  -c, --command <path>    Path to compiled main binary (default: target/debug/obrc[.exe])");
    println!("  -n, --iterations <n>    Number of measured iterations (default: 100)");
    println!("  -w, --warmup <n>        Warmup iterations before timing (default: 10)");
    println!("  -h, --help              Show this help text");
    println!();
    println!("Example:");
    println!("  cargo run --bin bench_main -- --command target/debug/obrc -n 500");
    println!("  cargo run --bin bench_main -- --command target/release/obrc -- --help");
    println!();
}
