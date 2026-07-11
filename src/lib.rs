use std::hint::black_box;
use std::fs::File;

pub fn primary_logic() {
    // Keep business logic in one place so benchmarks can call it directly.
    let _ = File::open("data/small_sample.csv").unwrap();

    
}

pub fn run() {
    let output = primary_logic();
    // Prevent compile-time removal in benchmarking/builds that may inline aggressively.
    let _ = black_box(output);
    println!("Done!");
}
