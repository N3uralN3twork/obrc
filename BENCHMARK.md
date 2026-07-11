# Benchmarking `main.rs` (`obrc`)

This repo includes two benchmark helpers:

- [`src/bin/bench_main.rs`](C:\Users\miqui\OneDrive\Programming\Rust\obrc\src\bin\bench_main.rs): end-to-end CLI benchmark (includes process startup/teardown overhead).
- [`src/bin/bench_logic.rs`](C:\Users\miqui\OneDrive\Programming\Rust\obrc\src\bin\bench_logic.rs): in-process benchmark of only the logic in `obrc::logic()`.

Both report:

- minimum
- 50th percentile (median)
- 95th percentile
- maximum
- mean
- runs per second (throughput)

## 1) Build once

```powershell
cargo build --release
```

## 2) Templates

### A) End-to-end CLI benchmark (process startup + execution)

```powershell
cargo run --bin bench_main -- --command target/release/obrc -n 200 -w 20
```

### B) In-process logic benchmark (recommended for core algorithm work)

```powershell
cargo run --bin bench_logic -- -n 200 -w 20
```

### C) Use defaults (debug binary for process benchmark)

```powershell
cargo run --bin bench_main
```

### D) In-process with custom options

```powershell
cargo run --bin bench_logic -- -n 50 -w 10
```

## 3) Compare profiles with the same workflow

```powershell
cargo build
cargo run --bin bench_main -- --command target/debug/obrc -n 50 -w 5
cargo run --bin bench_logic -- -n 50 -w 5

cargo build --release
cargo run --bin bench_main -- --command target/release/obrc -n 50 -w 5
cargo run --bin bench_logic -- -n 50 -w 5
```

## 4) Why use both

1. `bench_main` tells you what users feel in CLI latency.
2. `bench_logic` tells you how fast your Rust logic itself runs.

For `Hello World!`, `bench_logic` should be much smaller (sub-millisecond) while `bench_main` reflects process launch cost.

## 5) Output example

```text
Benchmarking in-process logic for 100 iterations (10 warmup)

Completed 100 timed runs
min   = 120.00 ns
p50   = 150.00 ns
p95   = 210.00 ns
max   = 240.00 ns
mean  = 155.00 ns
rps   = 6451612.90
```

## 6) Notes for repeatable results

- Run each benchmark at least 3 times and keep the median `mean`.
- Keep input dataset/workload constant across comparisons.
- Note commit SHA, machine, and build profile in your notes.
