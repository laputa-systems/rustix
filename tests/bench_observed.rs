#![cfg(all(
    feature = "process",
    feature = "time",
    not(any(target_os = "emscripten", target_os = "redox", target_os = "wasi")),
))]

#[path = "../benches/support/observed.rs"]
mod observed;

#[test]
fn clock_benchmark_reads_the_real_monotonic_clock() {
    observed::check_clock();
}

#[test]
fn getpid_benchmark_identifies_the_current_process() {
    observed::check_pid();
}
