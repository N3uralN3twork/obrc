build:
	cargo build --release

bench:
	cargo run --bin bench_logic -- --command target/release/obrc -n 1000 -w 5