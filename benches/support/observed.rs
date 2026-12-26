//! Observable clock and PID results used by the benchmark and its correctness checks.

use rustix::process::Pid;
use rustix::time::{ClockId, Timespec};

#[inline]
pub(super) fn rustix_clock(id: ClockId) -> Timespec {
    rustix::time::clock_gettime(id)
}

#[inline]
pub(super) fn libc_clock(id: libc::clockid_t) -> libc::timespec {
    let mut value = std::mem::MaybeUninit::<libc::timespec>::uninit();
    unsafe {
        assert_eq!(libc::clock_gettime(id, value.as_mut_ptr()), 0);
        value.assume_init()
    }
}

#[inline]
pub(super) fn rustix_pid() -> Pid {
    rustix::process::getpid()
}

#[inline]
pub(super) fn libc_pid() -> libc::pid_t {
    unsafe { libc::getpid() }
}

/// Check the two routes bracket the same monotonic clock, before any timed work.
pub(super) fn check_clock() {
    let before = rustix_clock(ClockId::Monotonic);
    let reference = libc_clock(libc::CLOCK_MONOTONIC);
    let after = rustix_clock(ClockId::Monotonic);
    let before = (i128::from(before.tv_sec), i128::from(before.tv_nsec));
    let reference = (i128::from(reference.tv_sec), i128::from(reference.tv_nsec));
    let after = (i128::from(after.tv_sec), i128::from(after.tv_nsec));
    for sample in [before, reference, after] {
        assert!((0..1_000_000_000).contains(&sample.1));
    }
    assert!(before <= reference && reference <= after);
}

/// Check both results identify the process performing the work.
pub(super) fn check_pid() {
    let expected = i64::from(std::process::id());
    assert_eq!(i64::from(rustix_pid().as_raw_pid()), expected);
    assert_eq!(i64::from(libc_pid()), expected);
}
